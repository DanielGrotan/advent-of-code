use std::collections::{HashMap, HashSet};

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

    let n = (graph.len() as f64).sqrt() as usize;

    let center = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&corner, _)| {
            dijkstra_all(&corner, |node| {
                graph[node].iter().map(|&neighbour| (neighbour, 1))
            })
        })
        .reduce(|mut distances, next| {
            distances.retain(|node, (_, distance)| {
                *distance == n - 1
                    && next.get(node).is_some_and(|(_, d)| *d == n - 1)
            });
            distances
        })
        .and_then(|distances| distances.into_keys().next())
        .unwrap();

    Ok(center.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("6", process(input)?);
        Ok(())
    }
}
