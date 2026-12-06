use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{self, char, newline},
    multi::{separated_list0, separated_list1},
    sequence::separated_pair,
};
use pathfinding::directed::dijkstra::dijkstra_all;

fn parse_input(input: &str) -> IResult<&str, Vec<(u64, Vec<u64>)>> {
    separated_list1(
        newline,
        separated_pair(
            complete::u64,
            char('-'),
            separated_list0(char(','), complete::u64),
        ),
    )
    .parse(input)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, lights) = parse_input(input).unwrap();

    let graph = lights
        .iter()
        .flat_map(|(id, ns)| {
            ns.iter().flat_map(move |n| [(*id, *n), (*n, *id)])
        })
        .fold(HashMap::<u64, HashSet<u64>>::new(), |mut g, (a, b)| {
            g.entry(a).or_default().insert(b);
            g
        });

    let references = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
    let n = (graph.len() as f64).sqrt().round() as i64;

    let dist_from = |start: u64| -> HashMap<u64, i64> {
        dijkstra_all(&start, |node| graph[node].iter().map(|&m| (m, 1)))
            .into_iter()
            .map(|(k, (_, c))| (k, c))
            .chain([(start, 0)])
            .collect()
    };

    let corners = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect::<Vec<_>>();

    let c0 = corners[0];
    let d0 = dist_from(c0);
    let c1 = *corners.iter().find(|&&c| d0[&c] == n - 1).unwrap();
    let d1 = dist_from(c1);

    let local = |id: u64| {
        let x = (d0[&id] - d1[&id] + n - 1) / 2;
        (x, d0[&id] - x)
    };

    let answer = [false, true]
        .into_iter()
        .cartesian_product([1, -1])
        .cartesian_product([1, -1])
        .filter_map(|((swap, sx), sy)| {
            let tf = |id: u64| {
                let (u, v) = local(id);
                let (u, v) = if swap { (v, u) } else { (u, v) };
                (sx * u, sy * v)
            };

            let (id0, rx0, ry0) = references[0];
            let (u0, v0) = tf(id0);
            let (tx, ty) = (rx0 - u0, ry0 - v0);

            references
                .iter()
                .all(|&(id, rx, ry)| {
                    let (u, v) = tf(id);
                    (u + tx, v + ty) == (rx, ry)
                })
                .then(|| {
                    let (u, v) = tf(2026);
                    format!("{},{}", u + tx, v + ty)
                })
        })
        .exactly_one()
        .unwrap();

    Ok(answer)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_process() -> miette::Result<()> {
        Ok(())
    }
}
