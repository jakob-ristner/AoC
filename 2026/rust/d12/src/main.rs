use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;  use std::iter::once;

use fxhash::FxHashMap;
use fxhash::FxHashSet;
use itertools::Itertools;
use nom::IResult;
use nom::Parser;
use nom::bytes::complete::tag;
use nom::bytes::complete::take_while1;
use nom::character::complete::anychar;
use nom::character::complete::line_ending;
use nom::character::complete::multispace0;
use nom::character::complete::multispace1;
use nom::multi::many1;
use nom::multi::separated_list1;
use nom::sequence::delimited;

fn main() {
    let input = include_str!("../input.txt");
    let (_, room_defs) = parse(input).unwrap();
    let dist = solve(&room_defs, 'T', Side::Right, Side::Left, 8).unwrap();

    println!("Part 1: {:?}", dist);
}

type MLookup = FxHashMap<(char, Side, Side, usize), Option<usize>>;

fn build_lookup(rds: &[RoomDef]) -> MLookup {
    let mut lookup = MLookup::default();
    for rd in rds {
        for pair in Side::all().into_iter().combinations(2) {
            let (from, to) = (pair[0], pair[1]);
            if let Some(d) = sp_mundane(rd, &from, &to) {
                lookup.insert((rd.name, from, to, 0), Some(d));
                lookup.insert((rd.name, to, from, 0), Some(d));
            }
        }
    }
    lookup
}

fn solve(room_defs: &[RoomDef], s_room: char, side_from: Side, side_to: Side, depth: usize) -> Option<usize> {
    let mut lookup = build_lookup(room_defs);
    let rds_map: FxHashMap<char, RoomDef> = room_defs.iter().map(|rd| (rd.name, rd.clone())).collect();
    dp(s_room, &side_from, &side_to, &mut lookup, depth, &rds_map)
}


fn dp(room: char, from: &Side, to: &Side, lookup: &mut MLookup, depth: usize, rds: &FxHashMap<char, RoomDef>) -> Option<usize> {
    let mut visited = FxHashSet::default();
    let rd = rds.get(&room).unwrap();
    let from_room_idx = from.to_middle_idx(rd.size);
    let goal_idx = to.to_middle_idx(rd.size);
    let start = (from_room_idx, *from);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0, start)));


    while let Some(Reverse((dist, (from_room_idx, from_side)))) = heap.pop() {
        visited.insert((from_room_idx, from_side));

        let current_room = &rd.recursive[from_room_idx];

        if from_room_idx == goal_idx && from_side == *to {
            return Some(dist);
        }

        for (adj, to_internal_side) in rd.recursive_adj[from_room_idx].iter().zip(Side::all().iter()) {
            let (to_idx, to_side, offset) = match adj {
                Some(idx) => (*idx, to_internal_side.inverse(), 1),
                None if from_room_idx == goal_idx => (from_room_idx, *to_internal_side, 0),
                _ => continue,
            };

            if visited.contains(&(to_idx, to_side)) {
                continue;
            }

            match lookup.get(&(*current_room, from_side, *to_internal_side, depth)) {
                Some(Some(c)) => {
                    heap.push(Reverse((dist + c + offset, (to_idx, to_side))));
                }
                None if depth > 0 => {
                    let res = dp(*current_room, &from_side, to_internal_side, lookup, depth - 1, rds);
                    if let Some(c) = res { heap.push(Reverse((dist + c + offset, (to_idx, to_side)))) }
                    lookup.insert((*current_room, from_side, *to_internal_side, depth), res);
                }
                _ => {}
            }
        }
    }
    None
}

fn sp_mundane(room_def: &RoomDef, from: &Side, to: &Side) -> Option<usize> {
    let from_idx = from.to_middle_idx(room_def.size);
    let to_idx = to.to_middle_idx(room_def.size);

    let mut dist = vec![None; room_def.size * room_def.size];
    dist[from_idx] = Some(0);
    let mut q = VecDeque::from_iter(once(from_idx));

    while let Some(i) = q.pop_front() {
        let d = dist[i].unwrap();
        if i == to_idx { return Some(d) }
        for &adj in room_def.mundane_adj[i].iter().flatten() {
            if dist[adj].is_none() {
                dist[adj] = Some(d + 1);
                q.push_back(adj);
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
struct RoomDef {
    name: char,
    size: usize,
    mundane_adj: Vec<[Option<usize>; 4]>,
    recursive: Vec<char>,
    recursive_adj: Vec<[Option<usize>; 4]>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    fn to_middle_idx(self, size: usize) -> usize {
        match self {
            Side::Top => size / 2,
            Side::Bottom => size * (size - 1) + size / 2,
            Side::Left => size / 2 * size,
            Side::Right => size / 2 * size + (size - 1),
        }
    }

    fn inverse(&self) -> Side {
        match self {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }

    fn all() -> [Side; 4] {
        [Side::Top, Side::Bottom, Side::Left, Side::Right]
    }
}

fn parse(input: &str) -> IResult<&str, Vec<RoomDef>> {
    many1(parse_room_def).parse(input)
}

fn parse_room_def(input: &str) -> IResult<&str, RoomDef> {
    let (input, name) = delimited(
        tag("Room \""),
        anychar,
        tag("\":"),
    ).parse(input)?;

    let (input, _) = multispace1(input)?;

    let (input, rec_lines) = separated_list1(
        line_ending,
        take_while1(|c| c != '\n' && c != '\r'),
    ).parse(input)?;

    let size = rec_lines.len();

    let recursive = to_recursive(rec_lines, size);

    let recursive_adj = (0..size * size)
        .map(|i| rec_adj(size, i))
        .collect();

    let (input, _) = multispace1(input)?;

    let (input, mundane_lines) = separated_list1(
        line_ending,
        take_while1(|c| c != '\n' && c != '\r'),
    ).parse(input)?;

    let mundane = to_mundane(mundane_lines, size);

    let mundane_adj = (0..size * size)
        .map(|i| mun_adj(&mundane, size, i))
        .collect();

    let (input, _) = multispace0(input)?;

    return Ok((input, RoomDef {
        name,
        size,
        mundane_adj,
        recursive,
        recursive_adj,
    }));

    fn mun_adj(g: &[bool], size: usize, i: usize) -> [Option<usize>; 4] {
        let x = i % size;
        let y = i / size;
        [
            (y > 0).then(|| i - size).filter(|&idx| g[idx]),
            (y < size - 1).then(|| i + size).filter(|&idx| g[idx]),
            (x > 0).then(|| i - 1).filter(|&idx| g[idx]),
            (x < size - 1).then(|| i + 1).filter(|&idx| g[idx]),
        ]
    }

    fn rec_adj(size: usize, i: usize) -> [Option<usize>; 4] {
        let x = i % size;
        let y = i / size;
        [
            (y > 0).then(|| i - size),
            (y < size - 1).then(|| i + size),
            (x > 0).then(|| i - 1),
            (x < size - 1).then(|| i + 1),
        ]
    }
}

fn to_mundane(input: Vec<&str>, size: usize) -> Vec<bool> {
    let mut mundane = Vec::with_capacity(size * size);
    for line in input {
        for c in line.chars() {
            match c {
                '.' => mundane.push(true),
                '#' => mundane.push(false),
                _ => panic!()
            }
        }
    }
    mundane
}

fn to_recursive(input: Vec<&str>, size: usize) -> Vec<char> {
    let mut recursive = Vec::with_capacity(size * size);
    for line in input {
        for c in line.chars() {
            recursive.push(c);
        }
    }
    recursive
}
