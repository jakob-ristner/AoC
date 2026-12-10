use std::collections::BinaryHeap;
use std::collections::VecDeque;
use std::fs;
use std::println;
use std::unreachable;

use fxhash::FxHashMap;
use nom::IResult;
use nom::Parser;
use nom::bytes::complete::take_while1;
use nom::character::complete::multispace0;
use nom::character::complete::line_ending;
use nom::multi::many1;
use nom::multi::separated_list1;
use std::cmp::Reverse;
use nom::sequence::terminated;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let (_, maps) = parse(&input).unwrap();
    let (p1, p2) = maps.iter().fold((1, 1), |(p1, p2), map| {
        let dist = multi_dist(map);
        let p1_fac = map.robots.iter().map(|&r| dist[r]).sum::<usize>();
        let p2_fac = broadcast(&map.robots, map, &dist);
        (p1 * p1_fac, p2 * p2_fac)
    });
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}


struct Reg {
    width: usize,
    height: usize,
    robots: Vec<usize>,
    shelters: Vec<usize>,
    adj: Vec<[Option<usize>; 4]>,
}

impl Reg {

    fn new(cells: Vec<bool>, width: usize, height: usize, robots: Vec<usize>, shelters: Vec<usize>) -> Self {
        let adj = (0..cells.len()).map(|i| {
            let row = i / width;
            let col = i % width;
        [
            (row > 0).then(|| i - width).filter(|&j| cells[j]),
            (col < width - 1).then(|| i + 1).filter(|&j| cells[j]),
            (row < height - 1).then(|| i + width).filter(|&j| cells[j]),
            (col > 0).then(|| i - 1).filter(|&j| cells[j]),
        ]
    })
    .collect::<Vec<_>>();
        Self {
            width,
            height,
            robots,
            shelters,
            adj,
        }
    }

    fn vec_adj(&self, state: &[usize]) -> [Option<Vec<usize>>; 4] {
        let mut movements: [Vec<usize>; 4] = std::array::from_fn(|_| Vec::with_capacity(state.len()));
        for &s in state {
            let n = self.adj[s];
            for (m, next) in movements.iter_mut().zip(n) {
                m.push(next.unwrap_or(s));
            }
        }
        movements.map(|m| (m != state).then_some(m))
    }
}

fn broadcast(start: &[usize], map: &Reg, dist: &[usize]) -> usize {
    let mut cost = FxHashMap::default();
    cost.insert(start.to_vec(), 0);

    let mut heap = BinaryHeap::new();
    heap.push(Reverse((usize::MAX, start.to_vec())));

    while let Some(Reverse((_, pos))) = heap.pop() {
        let curr_cost = cost[&pos];
        if pos.iter().all(|p| dist [*p] == 0) {
            return curr_cost;
        };
        for next in map.vec_adj(&pos).into_iter().flatten() {
            let new_cost = curr_cost + 1;
            if cost.get(&next).is_none_or(|&d| new_cost < d) {
                cost.insert(next.clone(), new_cost);
                heap.push(Reverse((new_cost + next.iter().map(|&s| dist[s]).max().unwrap(), next.clone())));
            }
        }
    }
    unreachable!()
}

fn multi_dist(map: &Reg) -> Vec<usize> {
    map.shelters.iter().fold(vec![usize::MAX; map.width * map.height], |mut out, &g| {
        let dist = single_dist(g, map);
        for i in 0..out.len() {
            out[i] = out[i].min(dist[i]);
        }
        out
    })
}

fn single_dist(goal: usize,  map: &Reg) -> Vec<usize> {
    let mut dist = vec![usize::MAX; map.width * map.height];
    let mut queue = VecDeque::new();
    dist[goal] = 0;
    queue.push_back(goal);
    while let Some(current) = queue.pop_front() {
        let current_distance = dist[current];
        for neighbor in map.adj[current].into_iter().flatten() {
            if dist[neighbor] == usize::MAX {
                dist[neighbor] = current_distance + 1;
                queue.push_back(neighbor);
            }
        }
    }
    dist
}

fn parse(input: &str) -> IResult<&str, Vec<Reg>> {
    terminated(
        separated_list1(many1(line_ending), nom_map),
        multispace0,
    )
    .parse(input)
}

fn nom_map(input: &str) -> IResult<&str, Reg> {
    let (input, lines) = separated_list1(
        line_ending,
        take_while1(|c| c != '\n' && c != '\r'),
    )
    .parse(input)?;
    Ok((input, parse_map(&lines)))
}

fn parse_map(lines: &[&str]) -> Reg {
    let height = lines.len();
    let width = lines.first().map_or(0, |l| l.chars().count());

    let mut cells = vec![false; width * height];
    let mut robots = Vec::new();
    let mut goals = Vec::new();

    for (row, line) in lines.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let index = row * width + col;
            match ch {
                '.' => cells[index] = true,
                '@' => {
                    cells[index] = true;
                    robots.push(index);
                }
                'S' => {
                    cells[index] = true;
                    goals.push(index);
                }
                _ => {}
            }
        }
    }

    Reg::new(cells, width, height, robots, goals)
}