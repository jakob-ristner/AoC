use std::{fs, println};

use nom::IResult;
use nom::bytes::complete::tag;
use nom::sequence::preceded;
use nom::{Parser, character::complete::*, sequence::terminated};

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input file");
    let (_, model) = parse(&input).unwrap();
    let p1 = solve(&model, 0);
    let p2 = solve(&model, 10_u64.pow(14));

    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}

#[derive(Debug)]
struct Model {
    seed: Vec<char>,
    start: u64,
    length: u64,
}

fn solve(model: &Model, offset: u64) -> String {
    let n = model.seed.len() as u64;
    (model.start + offset..model.start + model.length + offset)
        .map(|i| model.seed[copied_from(n, i - 1) as usize])
        .collect()
}

fn copied_from(n: u64, i: u64) -> u64 {
    if i < n {
        return i;
    }
    let d = ((8 * (i - n) + 1).isqrt() + 1) / 2;
    copied_from(n, (d * d + 3 * d) / 2 + n - i - 2)
}

fn parse(input: &str) -> IResult<&str, Model> {
    (
        terminated(preceded((tag("Seed:"), space1), alpha1), line_ending),
        terminated(preceded((tag("Password start:"), space1), u64), line_ending),
        preceded((tag("Password length:"), space1), u64),
    ).map(|(seed, start, length): (&str, u64, u64)| Model {
        seed: seed.chars().collect(),
        start,
        length,
    }).parse(input)
}
