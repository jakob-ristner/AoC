use std::{fs, ops::{Add, Sub}, println};

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let g = parse(&input);

    let g = deduce(&g).unwrap();
    let g2 = solve(&g).unwrap();

    println!("Part 1: {}", ans(&g));
    println!("Part 2: {}", ans(&g2));
}

struct Frame {
    changed: Vec<usize>,
    candidates: Vec<Trace>,
    pos: usize,
    next: usize,
}

fn new_frame(g: &Graph) -> Option<Frame> {
    let pos = g.grid.iter().position(|&t| t == Trace::Damaged)?;
    Some(Frame { pos, candidates: eligible_traces(&g.i_to_p(pos), g), next: 0, changed: Vec::new() })
}

fn solve(g: &Graph) -> Result<Graph, InfeasibleError> {
    let mut g = g.clone();
    let mut stack = Vec::new();
    let frame = new_frame(&g).unwrap();
    stack.push(frame);
    let num_nodes = (0..g.grid.len())
        .filter(|&i| g.grid[i] != Trace::Wall)
        .count();

    while let Some(frame) = stack.last_mut() {
        for i in frame.changed.drain(..) {
            g.grid[i] = Trace::Damaged;
        }

        if frame.next >= frame.candidates.len() {
            stack.pop();
            continue;
        }

        let t = frame.candidates[frame.next];
        frame.next += 1;

        let p = g.i_to_p(frame.pos);
        g.set(&p, t);
        frame.changed.push(frame.pos);

        let seeds: Vec<usize> = Dir::dirs().iter()
            .map(|&d| p + d.delta())
            .filter(|q| g.get(q) == Some(Trace::Damaged))
            .map(|q| g.p_to_i(&q))
            .collect();

        match deduce_queue(&mut g, seeds) {
            Ok(set) => {frame.changed.extend(set);},
            Err(_) => continue,
        }

        if frame.changed.iter().any(|&i| has_premature_loop(&g, i, num_nodes)) {
            continue;
        }

        match new_frame(&g) {
            Some(f) => stack.push(f),
            None  => return Ok(g),
        }
    }
    Err(InfeasibleError)
}

fn has_premature_loop(g: &Graph, start: usize, total: usize) -> bool { 
    let mut prev = usize::MAX;
    let mut cur = start;
    let mut count = 0;

    loop {
        count += 1;

        if count > total {
            return false;
        }

        let p = g.i_to_p(cur);
        let mut next = None;
        for d in g.grid[cur].to_dirs() {
            let q = p + d.delta();
            match g.get(&q) {
                Some(Trace::Damaged) | None => {return false},
                Some(nt) if nt.connectable_from(d.opposite()) != Connectability::Must => return false,
                Some(_) => {},
            }
            let n = g.p_to_i(&q);
            if n != prev && next.is_none() { next = Some(n) }
        }
        let Some(n) = next else { return false };

        prev = cur;
        cur = n;
        if cur == start {
            return count < total;
        }
    }
}

#[derive(Debug)]
struct InfeasibleError;

fn deduce(g: &Graph) -> Result<Graph, InfeasibleError> {
    let mut g = g.clone();
    let seeds = (0..g.grid.len())
        .filter(|&i| g.grid[i] == Trace::Damaged)
        .collect();
    deduce_queue(&mut g, seeds)?;
    Ok(g)
}

fn parse(input: &str) -> Graph {
    let chars = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut graph = Graph::new(chars[0].len(), chars.len());
    for (y, line) in chars.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if let Some(trace) = Trace::try_from(c) {
                graph.grid[y * graph.width + x] = trace;
            }
        }
    }
    graph
}

fn ans(g: &Graph) -> i64 {
    g.grid.iter()
        .enumerate()
        .map(|(i, t)| {
            let p = g.i_to_p(i);
            t.ms() * (1 + p.y + p.x * 1000)
        })
        .sum()
}

fn deduce_queue(g: &mut Graph, mut q: Vec<usize>) -> Result<Vec<usize>, InfeasibleError> {
    let mut set= Vec::new();
    while let Some(i) = q.pop() {
        if !(g.grid[i] == Trace::Damaged) {
            continue;
        }
        let p = P {
            x: (i % g.width) as i64,
            y: (i / g.width) as i64,
        };
        match eligible_traces(&p, g).as_slice() {
            [] => {
                for i in set {
                    g.grid[i] = Trace::Damaged;
                }
                return Err(InfeasibleError);
            },
            [trace] => {
                g.set(&p, *trace);
                set.push(i);
                for dir in Dir::dirs() {
                    let next = p + dir.delta();
                    if g.get(&next) == Some(Trace::Damaged) {
                        q.push(g.p_to_i(&next));
                    }
                }
            },
            _ => {},
        }
    }

    Ok(set)
}

fn eligible_traces(from: &P, g: &Graph) -> Vec<Trace> {
    Trace::placeable()
        .into_iter()
        .filter(|t| {
            Dir::dirs().into_iter().all(|dir| {
                let opens = t.connectable_from(dir) == Connectability::Must;
                match connectable(from, dir, g) {
                    Connectability::Cannot => !opens,
                    Connectability::Must => opens,
                    Connectability::Can => true,
                }
            })
        })
        .collect()
}

fn connectable(from: &P, dir: Dir, g: &Graph) -> Connectability {
    let next = *from + dir.delta();
    if let Some(trace) = g.get(&next) {
        trace.connectable_from(dir.opposite())
    } else {
        Connectability::Cannot
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Graph {
    grid: Vec<Trace>,
    width: usize,
    height: usize,
}

impl Graph {
    fn new(width: usize, height: usize) -> Self {
        Self {
            grid: vec![Trace::Damaged; width * height],
            width,
            height,
        }
    }

    fn set(&mut self, p: &P, trace: Trace) {
        let i = self.p_to_i(p);
        self.grid[i] = trace;
    }

    fn get(&self, p: &P) -> Option<Trace> {
        if p.x < 0 || p.y < 0 || p.x >= self.width as i64 || p.y >= self.height as i64 {
            return None;
        }
        let t= self.grid[(p.y as usize) * self.width + (p.x as usize)];
        match t {
            Trace::Wall => None,
            _ => Some(t),
        }
    }

    fn p_to_i(&self, p: &P) -> usize {
        (p.y as usize) * self.width + (p.x as usize)
    }

    fn i_to_p(&self, i: usize) -> P {
        P {
            x: (i % self.width) as i64,
            y: (i / self.width) as i64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct P {
    x: i64,
    y: i64,
}

impl Add for P {
    type Output = P;

    fn add(self, other: P) -> P {
        P {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for P {
    type Output = P;

    fn sub(self, other: P) -> P {
        P {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(&self) -> P {
        match self {
            Dir::Up => P { x: 0, y: -1 },
            Dir::Down => P { x: 0, y: 1 },
            Dir::Left => P { x: -1, y: 0 },
            Dir::Right => P { x: 1, y: 0 },
        }
    }

    fn opposite(&self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    fn dirs() -> [Dir; 4] {
        [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Connectability {
    Must, 
    Can, 
    Cannot,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trace {
    Wall,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Trace {
    fn try_from(c: char) -> Option<Trace> {
        match c {
            '.' => Some(Trace::Damaged),
            '|' => Some(Trace::Vertical),
            '-' => Some(Trace::Horizontal),
            'F' => Some(Trace::DownRight),
            '7' => Some(Trace::DownLeft),
            'L' => Some(Trace::UpRight),
            'J' => Some(Trace::UpLeft),
            '#' => Some(Trace::Wall),
            _ => None,
        }
    }

    fn placeable() -> Vec<Trace> {
        vec![
            Trace::Vertical,
            Trace::Horizontal,
            Trace::DownRight,
            Trace::DownLeft,
            Trace::UpRight,
            Trace::UpLeft,
        ]
    }

    fn ms(&self) -> i64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
            _ => 0
        }
    }

    fn to_dirs(self) -> Vec<Dir> {
        match self {
            Trace::Vertical => vec![Dir::Up, Dir::Down],
            Trace::Horizontal => vec![Dir::Left, Dir::Right],
            Trace::DownRight => vec![Dir::Down, Dir::Right],
            Trace::DownLeft => vec![Dir::Down, Dir::Left],
            Trace::UpRight => vec![Dir::Up, Dir::Right],
            Trace::UpLeft => vec![Dir::Up, Dir::Left],
            Trace::Damaged => Dir::dirs().to_vec(),
            Trace::Wall => vec![],
        }
    }

    fn connectable_from(&self, dir: Dir) -> Connectability {
        match (self, dir) {
            (Trace::Vertical, Dir::Up) => Connectability::Must,
            (Trace::Vertical, Dir::Down) => Connectability::Must,
            (Trace::Horizontal, Dir::Left) => Connectability::Must,
            (Trace::Horizontal, Dir::Right) => Connectability::Must,
            (Trace::DownRight, Dir::Down) => Connectability::Must,
            (Trace::DownRight, Dir::Right) => Connectability::Must,
            (Trace::DownLeft, Dir::Down) => Connectability::Must,
            (Trace::DownLeft, Dir::Left) => Connectability::Must,
            (Trace::UpRight, Dir::Up) => Connectability::Must,
            (Trace::UpRight, Dir::Right) => Connectability::Must,
            (Trace::UpLeft, Dir::Up) => Connectability::Must,
            (Trace::UpLeft, Dir::Left) => Connectability::Must,
            (Trace::Damaged, _) => Connectability::Can,
            _ => Connectability::Cannot,
        }
    }
}
