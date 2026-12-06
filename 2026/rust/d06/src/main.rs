use fxhash::{FxHashMap, FxHashSet};
use nom::{IResult, Parser, bytes::complete::tag, character::complete::{i64, newline}, multi::separated_list1, sequence::separated_pair};


type Graph = FxHashMap<i64, FxHashSet<i64>>;

fn main() {
    let input = include_str!("../input.txt");

    let (square, positions) = parse(input);

    let p1 = p1(&square);
    let p2 = p2(&positions).unwrap();

    println!("Part 1: {}", p1);
    println!("Part 2: {:?}", p2);
}

fn p2(positions: &FxHashMap<i64, P>) -> Option<P> {
    let src = [
        positions.get(&1)?.to_owned(),
        positions.get(&2)?.to_owned(),
        positions.get(&3)?.to_owned(),
    ];
    let dst = [
        (47, 30),
        (29, 59),
        (56, 35),
    ];

    let from = positions.get(&2026)?.to_owned();

    map_point(src, dst, from)
}

type P = (i64, i64);

fn sub(a: P, b: P) -> P { (a.0 - b.0, a.1 - b.1) }

fn map_point(src: [P; 3], dst: [P; 3], p: P) -> Option<P> {
    let u = sub(src[1], src[0]);
    let v = sub(src[2], src[0]);
    let u2 = sub(dst[1], dst[0]);
    let v2 = sub(dst[2], dst[0]);

    let det = u.0 * v.1 - u.1 * v.0;
    if det == 0 {
        return None; 
    }

    let n = [
        [u2.0 * v.1 - v2.0 * u.1, -u2.0 * v.0 + v2.0 * u.0],
        [u2.1 * v.1 - v2.1 * u.1, -u2.1 * v.0 + v2.1 * u.0],
    ];

    let d = sub(p, src[0]);
    let nx = n[0][0] * d.0 + n[0][1] * d.1;
    let ny = n[1][0] * d.0 + n[1][1] * d.1;

    if nx % det != 0 || ny % det != 0 {
        return None;
    }
    Some((dst[0].0 + nx / det, dst[0].1 + ny / det))
}

fn p1(square_graph: &[Vec<i64>]) -> i64 {
    let sq_side = square_graph.len();
    square_graph[sq_side / 2][sq_side / 2]
}

fn parse(input: &str) -> (Vec<Vec<i64>>, FxHashMap<i64, P>) {

    let (_, graph) = parse_graph(input).unwrap();

    let n = (graph.len() as f64).sqrt().round() as usize;
    assert_eq!(n * n, graph.len(), "not square");

    let corner = *graph.iter().find(|(_, v)| v.len() == 2).unwrap().0;

    let mut grid = vec![vec![0; n]; n];
    let mut placed = FxHashSet::default();
    let mut positions = FxHashMap::default();

    for r in 0..n {
        for c in 0..n {
            let id = match (r, c) {
                (0, 0) => corner,
                (0, _) => *graph[&grid[0][c - 1]]
                    .iter()
                    .find(|&x| !placed.contains(x) && graph[x].len() < 4)
                    .unwrap(),
                (_, 0) => *graph[&grid[r - 1][0]]
                    .iter()
                    .find(|&x| !placed.contains(x))
                    .unwrap(),
                _ => {
                    let left = &graph[&grid[r][c - 1]];
                    *graph[&grid[r - 1][c]]
                        .iter()
                        .find(|&x| !placed.contains(x) && left.contains(x))
                        .unwrap()
                }
            };
            grid[r][c] = id;
            positions.insert(id, (r as i64, c as i64));
            placed.insert(id);
        }
    }
    (grid, positions)
}

fn parse_graph(input: &str) -> IResult<&str, Graph> {
    let (input, edges) = separated_list1(
        newline,
        separated_pair(i64, tag("-"), separated_list1(tag(","), i64)),
    )
    .parse(input)?;

    let graph = edges
        .into_iter()
        .flat_map(|(from, tos)| tos.into_iter().map(move |to| (from, to)))
        .fold(Graph::default(), |mut g, (a, b)| {
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
            g
        });

    Ok((input, graph))
}
