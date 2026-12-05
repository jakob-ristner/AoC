use nom::{
    branch::alt, bytes::complete::tag, character::complete::{char, multispace0, space1, usize}, combinator::{all_consuming, map}, multi::separated_list1, sequence::{delimited, preceded, separated_pair, terminated}, IResult, Parser
};

const LIMIT: usize = 10_000;

fn main() {
    let input = include_str!("../input.txt");
    let (_, insts) = parse(input).unwrap();
    let mut cache = Cache::new(insts.len());
    let p1 = p1(&insts, &mut cache);
    let p2 = p2(&insts, &mut cache);
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}

struct Cache {
    n: usize,
    data: Vec<usize>,
    ready: Vec<bool>,
}

impl Cache {
    fn new(n: usize) -> Self {
        Self { n, data: vec![0; LIMIT * n], ready: vec![false; LIMIT] }
    }

    fn successors(&mut self, value: usize, insts: &[Inst]) -> &[usize] {
        let v = value;
        let slot = &mut self.data[v * self.n..(v + 1) * self.n];
        if !self.ready[v] {
            for (out, inst) in slot.iter_mut().zip(insts) {
                *out = inst.apply(value)
            }
            self.ready[v] = true;
        }
        slot
    }
}

fn p2(insts: &[Inst], cache: &mut Cache) -> usize {
    let mut seen = vec![false; LIMIT];
    let mut queue = vec![0];

    while let Some(value) = queue.pop() {
        for &next in cache.successors(value, insts) {
            if !seen[next] {
                seen[next] = true;
                queue.push(next);
            }
        }
    }
    seen.iter().enumerate().filter(|&(_, &x)| x).map(|(i, _)| i).sum()
}

fn p1(insts: &[Inst], cache: &mut Cache) -> usize {
    let mut seen = vec![false; LIMIT];
    let mut queue = vec![0];

    for _ in 0..3 {
        let mut next_queue = Vec::new();
        for value in queue {
            for &next in cache.successors(value, insts) {
                if !seen[next] {
                    seen[next] = true;
                    next_queue.push(next);
                }
            }
        }
        queue = next_queue;
    }
    seen.iter().enumerate().filter(|&(_, &x)| x).map(|(i, _)| i).sum()
}


enum Inst {
    App(usize),
    Mul(usize),
    Div(usize),
    Rep(usize, usize),
    Oct,
}

impl Inst {
    fn apply(&self, value: usize) -> usize {
        fn replace(n: usize, from: &usize, to: &usize) -> usize {
            let mut n = n;
            let mut place = 1;
            let mut result = 0;

            if *from == 0 && n == 0 {
                return *to;
            }

            while n > 0 {
                let digit = n % 10;
                if digit == *from {
                    result += to * place
                } else {
                    result += digit * place
                }
                n /= 10;
                place *= 10;
            }

            result
        }

        fn decimal_to_octal(n: usize) -> usize {
            let mut n = n;
            let mut octal = 0;
            let mut place = 1;
            while n > 0 {
                octal += (n % 8) * place;
                n /= 8;
                place *= 10;
            }
            octal
        }

        let res = match self {
            Inst::App(n) => value * 10 + n,
            Inst::Mul(n) => value * n,
            Inst::Div(n) => value / n,
            Inst::Rep(from, to) => replace(value, from, to),
            Inst::Oct => decimal_to_octal(value),
        };
        if res >= LIMIT { value } else { res }
    }
}


fn parse(input: &str) -> IResult<&str, Vec<Inst>> {
    use Inst::*;
    all_consuming(terminated(separated_list1(
        space1,
        delimited(char('['), alt((
            map(
                separated_pair(usize, tag("->"), usize),
                |(from, to)| Rep(from, to),
            ),
            map(preceded(char('*'), usize), Mul),
            map(preceded(char('/'), usize), Div),
            map(usize, App),
            map(tag("oct"), |_| Oct),
            map(tag("bksp"), |_| Div(10)),
        )), char(']'))
    ), multispace0)).parse(input)
}
