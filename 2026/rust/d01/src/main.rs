use std::collections::HashMap;

fn main() {
    println!("Hello, world!");
    let input = include_str!("input.txt");

    let map = parse(input);

    let mut pairs: Vec<(&u32, &u32)> = map.iter().collect();

    pairs.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let p1: u32 = pairs[..3].iter().map(|(a, _)| *a).product();
    let p2: u32 = pairs[pairs.len()-3..].iter().map(|(a, _)| *a).product();

    println!("{}", p1);
    println!("{}", p2);
}

fn parse(input: &str) -> HashMap<u32, u32> {
    let mut map: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        let num: u32 = line.parse().unwrap();
        *map.entry(num).or_insert(0) += 1;
    }
    map
}
