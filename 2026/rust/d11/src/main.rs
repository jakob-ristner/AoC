use std::{iter::once, ops::RangeInclusive, println};

use nom::{IResult, branch::alt, bytes::complete::tag, character::complete::{i64, line_ending, space1}, combinator::opt, multi::separated_list1, sequence::separated_pair};
use nom::Parser;
use rangemap::RangeInclusiveSet;

type R = RangeInclusive<i64>;
type RSet = RangeInclusiveSet<i64>;

fn main() {
    let input = include_str!("../input.txt");
    let (_, exprs) = parse(input).unwrap();

    let p1 = p1(&exprs, 2026);
    let p2 = p2(&exprs, 2026);

    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
}

fn p1(exprs: &[(Op, Option<Cond>)], start: i64) -> i64 {
    exprs.iter().fold(start, |acc, (op, cond)| {
        let passes = cond.as_ref().is_none_or(|c| c.pass(&acc));
        match op {
            _ if !passes => acc,
            Op::Add(rhs) => acc + rhs,
            Op::Sub(lhs) => lhs - acc,
        }
    })
}

fn p2(exprs: &[(Op, Option<Cond>)], start: i64) -> usize {
    let set = exprs.iter().rev().fold(RSet::from_iter(once(start..=start)), |set, (op, cond)| {
        set.into_iter().fold(RSet::new(), |mut acc, range| {
            prod_by(&range, op, cond).into_iter().flatten().for_each(|prev| acc.insert(prev));
            acc
        })
    });
    set.iter().map(|r| (*r.end() - *r.start() + 1) as usize).sum()
}

fn restrict(cond: &Option<Cond>, range: &R, negate: bool) -> Option<R> {
    let (lower, upper) = match (cond, negate) {
        (None, false)              => (None, None),
        (None, true)               => return None,
        (Some(Cond::Lt(x)), false) => (None, Some(x - 1)),
        (Some(Cond::Gt(x)), false) => (Some(x + 1), None), 
        (Some(Cond::Lt(x)), true)  => (Some(*x), None),
        (Some(Cond::Gt(x)), true)  => (None, Some(*x)),
    };

    let start = lower.map_or(*range.start(), |l| (*range.start()).max(l));
    let end = upper.map_or(*range.end(), |u| (*range.end()).min(u));

    (start <= end).then_some(start..=end)
}

fn prod_by(to: &R, op: &Op, cond: &Option<Cond>) -> [Option<R>; 2] {
    let from = match op {
        Op::Add(rhs) => to.start() - rhs..=to.end() - rhs,
        Op::Sub(lhs) => lhs - to.end()..=lhs - to.start(),
    };
    [
        restrict(cond,&from, false),
        restrict(cond,to, true)
    ]
}

enum Op {
    Add(i64),
    Sub(i64),
}

enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn pass(&self, acc: &i64) -> bool {
        match self {
            Cond::Lt(value) => acc < value,
            Cond::Gt(value) => acc > value,
        }
    }
}

fn parse(input: &str) -> IResult<&str, Vec<(Op, Option<Cond>)>> {
    separated_list1(line_ending, ass).parse(input)
}

fn ass(input: &str) -> IResult<&str, (Op, Option<Cond>)> {
    let (input, _) = (tag("acc"), space1, tag("="), space1).parse(input)?;
    let (input, expr) = op(input)?;
    Ok((input, expr))
}

fn op(input: &str) -> IResult<&str, (Op, Option<Cond>)> {
    let (input, expr) = alt((
        add,
        sub,
    )).parse(input)?;
    Ok((input, expr))
}

fn cond(input: &str) -> IResult<&str, Cond> {
    let (input, _) = (space1, tag("if"), space1).parse(input)?;
    let (input, cond) = alt((
        gt,
        lt,
    )).parse(input)?;
    Ok((input, cond))
}

fn gt(input: &str) -> IResult<&str, Cond> {
    let (input, (_, lit)) = separated_pair(tag("acc"), (space1, tag(">"), space1), i64).parse(input)?;
    Ok((input, Cond::Gt(lit)))
}

fn lt(input: &str) -> IResult<&str, Cond> {
    let (input, (_, lit)) = separated_pair(tag("acc"), (space1, tag("<"), space1), i64).parse(input)?;
    Ok((input, Cond::Lt(lit)))
}

fn add(input: &str) -> IResult<&str, (Op, Option<Cond>)> {
    let (input, (_, lit)) = separated_pair(tag("acc"), (space1, tag("+"), space1), i64).parse(input)?;
    let (input, cond) = opt(cond).parse(input)?;
    Ok((input, (Op::Add(lit), cond)))

}

fn sub(input: &str) -> IResult<&str, (Op, Option<Cond>)> {
    let (input, (lit, _)) = separated_pair(i64, (space1, tag("-"), space1), tag("acc")).parse(input)?;
    let (input, cond) = opt(cond).parse(input)?;
    Ok((input, (Op::Sub(lit), cond)))
}


