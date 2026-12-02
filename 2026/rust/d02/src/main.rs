use std::{collections::HashMap, println};

use itertools::Itertools;

fn main() {
    let map = compute_repeating_dist();
    
    let input = include_str!("../input.txt");
    let colors = parse(input);

    let p1 = p1(&colors, &map);
    let p2 = p2(&colors, &map);

    println!("part 1: {}\npart 2: {}", p1, p2);
}

fn p2(colors: &[Color], map: &HashMap<(Color, Color), usize>) -> usize {
    let mut pos = Color::Red;
    let mut colors = colors.to_vec();
    let mut dist = 0;

    while !colors.is_empty() {
        let (i, max_dist) = colors.iter().enumerate().map(|(i, &c)| (i, map[&(pos, c)])).max_by_key(|&(_, d)| d).unwrap();
        dist += max_dist;
        pos = colors.remove(i);
    }
    dist
}

fn p1(colors: &[Color], map: &HashMap<(Color, Color), usize>) -> usize {
    [vec![Color::Red], colors.to_vec()].concat().windows(2).map(|w| map[&(w[0], w[1])]).sum()
}

fn parse(input: &str) -> Vec<Color> {
    input
        .chars()
        .map(Color::from)
        .collect()
}

fn compute_repeating_dist() -> HashMap<(Color, Color), usize> {
    let mut dist = HashMap::new();
    let len = ROYGBV.len();
    for [(i, &c1), (j, &c2)] in ROYGBV.iter().enumerate().array_combinations() {
        dist.insert((c1, c2), (len - i + j) % len);
        dist.insert((c2, c1), (len - j + i) % len);
    }
    for &c in &ROYGBV {
        dist.insert((c, c), len);
    }
    dist
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

const ROYGBV: [Color; 6] = [
    Color::Red,
    Color::Orange,
    Color::Yellow,
    Color::Green,
    Color::Blue,
    Color::Violet,
];

impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("invalid color"),
        }
    }
}
