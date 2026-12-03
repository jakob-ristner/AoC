use std::println;
use fxhash::FxHashSet;

fn main() {
    let input = include_str!("../input.txt");
    let set = parse(input);
    let p1 = solve(&set, false);
    let p2 = solve(&set, true);
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}

type Pos = (usize, usize);

fn parse(input: &str) -> FxHashSet<Pos> {
    let mut set = FxHashSet::default();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                set.insert((x, y));
            }
        }
    }
    set
}

fn solve(set: &FxHashSet<Pos>, rot_allowed: bool) -> usize {
    let max_x = set.iter().map(|(x, _)| *x).max().unwrap();
    let max_y = set.iter().map(|(_, y)| *y).max().unwrap();

    let viable_corners = set.iter().filter(|(x, y)| *x < max_x && *y < max_y);
    let mut ctr = 0;
    for &(x, y) in viable_corners {
        ctr += set.iter().filter(|(x2, y2)| (rot_allowed || *y2 == y) && *x2 > x && *y2 >= y && completes_square(set, (x, y), (*x2, *y2))).count();
    }

    ctr
}

fn completes_square(
    set: &FxHashSet<(usize, usize)>,
    (x, y): (usize, usize),
    (x2, y2): (usize, usize)
) -> bool {
    let (dx, dy) = (x2 - x, y2 - y);

    let check = || {
        let p3 @ (x3, y3) = (x2.checked_sub(dy)?, y2.checked_add(dx)?);
        let p4 = (x3.checked_sub(dx)?, y3.checked_sub(dy)?);
        Some(set.contains(&p3) && set.contains(&p4))
    };

    check().unwrap_or(false)
}