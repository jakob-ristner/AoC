use std::println;
use itertools::Itertools;

fn main() {
    let input = include_str!("../input.txt");
    let barcodes = parse(&input);
    let p1 = p1(&barcodes);
    let p2 = p2(&barcodes);
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn p1(barcodes: &[Vec<char>]) -> usize {
    barcodes.iter().map(|line| min_sol(line).unwrap()).sum()
}

fn p2(barcodes: &[Vec<char>]) -> usize {
    min_sol(&barcodes.concat()).unwrap()
}

fn min_sol(barcode: &[char]) -> Option<usize> {
    (1..=barcode.len()).find(|&len| solvable(barcode, len))
}

fn solvable(barcode: &[char], length: usize) -> bool {
    (0..length).all(|i| {
        barcode
            .iter()
            .skip(i)
            .step_by(length)
            .filter(|&&c| c != '?')
            .all_equal()
    })
}