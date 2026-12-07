use std::{iter::once, println};
use fxhash::{FxHashMap, FxHashSet};
use nom::{IResult, Parser, branch::alt, bytes::complete::tag, character::complete::{alpha1, i64, line_ending, space1}, combinator::map, multi::separated_list1, sequence::{preceded, separated_pair}};
use z3::{Solver, ast::Real};
use Expr::*;

fn main() {
    let input = include_str!("../input.txt");
    let (_, model) = parse(input).unwrap();

    let (p1, p2) = solve(&model);
    println!("Part 1: {:?}", p1);
    println!("Part 2: {:?}", p2);
}

type P = (i64, i64);

#[derive(Debug, Eq, PartialEq, Clone)]
enum Expr {
    Abs(P),
    Rel(P, String),
    Bet(String, String),
}

impl Expr {
    fn vars(&self) -> Vec<&String> {
        match self {
            Abs(_) => vec![],
            Rel(_, from) => vec![from],
            Bet(a, b) => vec![a, b],
        }
    }
}

type Cons = (String, Expr);

#[derive(Debug, Eq, PartialEq, Clone)]
struct Model {
    cons: Vec<Cons>,
    vars: FxHashSet<String>,
}

fn solve(model: &Model) -> (P, P) {
    let mut var_map = FxHashMap::default();
    for v in &model.vars {
        let x = Real::fresh_const(&format!("{}_x", v));
        let y = Real::fresh_const(&format!("{}_y", v));
        var_map.insert(v.clone(), (x, y));
    }
    let solver = Solver::new();

    let r = |n: i64| Real::from_rational(n, 1);
    let two = r(2);

    for (lhs, rhs) in &model.cons {
        let (lhs_x, lhs_y) = var_map.get(lhs).unwrap();
        match rhs {
            Abs((x, y)) => {
                solver.assert(lhs_x.eq(r(*x)));
                solver.assert(lhs_y.eq(r(*y)));
            }
            Rel((dx, dy), from) => {
                let (fx, fy) = var_map.get(from).unwrap();
                solver.assert(lhs_x.eq(&(fx + &r(*dx))));
                solver.assert(lhs_y.eq(&(fy + &r(*dy))));
            }
            Bet(a, b) => {
                let (ax, ay) = var_map.get(a).unwrap();
                let (bx, by) = var_map.get(b).unwrap();
                solver.assert(lhs_x.eq(&((ax + bx) / &two)));
                solver.assert(lhs_y.eq(&((ay + by) / &two)));
            }
        }
    }

    let (shovel_x, shovel_y) = var_map.get("SHOVEL").unwrap();
    let (x_x, x_y) = var_map.get("X").unwrap();

    let solutions = solver.solutions([shovel_x, shovel_y, x_x, x_y], false).take(1).next().unwrap();
    let to_i64 = |v: &Real| {
        let (n, d) = v.as_rational().unwrap();
        assert_eq!(d, 1);
        n
    };

    ((
        to_i64(&solutions[0]),
        to_i64(&solutions[1]),
    ), (
        to_i64(&solutions[2]),
        to_i64(&solutions[3]),
    ))
}

fn parse(input: &str) -> IResult<&str, Model> {
    map(
        separated_list1(line_ending, cons),
        |cons: Vec<(String, Expr)>| {
            let vars = cons
                .iter()
                .flat_map(|(lhs, rhs)| once(lhs).chain(rhs.vars()))
                .cloned()
                .collect();
            Model { cons, vars }
        },
    )
    .parse(input)
}

fn cons(input: &str) -> IResult<&str, Cons> {
    separated_pair(
        alpha1.map(|s: &str| s.to_string()),
        (space1, tag("is"), space1),
        alt((abs, rel, bet)),
    )
    .parse(input)
}

fn abs(input: &str) -> IResult<&str, Expr> {
    preceded((tag("at"), space1), separated_pair(i64, tag(","), i64)).map(|(x, y)| Abs((x, y))).parse(input)
}

fn rel(input: &str) -> IResult<&str, Expr> {
    map(
        separated_pair(
            separated_pair(i64, tag(","), i64),
            (space1, tag("from"), space1),
            alpha1,
        ),
        |(xy, from): ((i64, i64), &str)| Rel(xy, from.to_string()),
    )
    .parse(input)
}

fn bet(input: &str) -> IResult<&str, Expr> {
    map(
        preceded(
            (tag("between"), space1),
            separated_pair(alpha1, (space1, tag("and"), space1), alpha1),
        ),
        |(a, b): (&str, &str)| Bet(a.to_string(), b.to_string()),
    )
    .parse(input)
}

