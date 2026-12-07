use std::collections::HashMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::{complete::take_while1, tag},
    character::complete::{self, line_ending, multispace1},
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

#[derive(Debug, Clone)]
enum Position {
    At { x: i32, y: i32 },
    From { dx: i32, dy: i32, reference: String },
    Between { first: String, second: String },
}

fn identifier(input: &str) -> IResult<&str, String> {
    take_while1(|c: char| c.is_ascii_uppercase())
        .map(str::to_string)
        .parse(input)
}

fn coordinates(input: &str) -> IResult<&str, (i32, i32)> {
    separated_pair(complete::i32, tag(","), complete::i32).parse(input)
}

fn at(input: &str) -> IResult<&str, (i32, i32)> {
    preceded((tag("at"), multispace1), coordinates).parse(input)
}

fn from(input: &str) -> IResult<&str, (i32, i32, String)> {
    (
        coordinates,
        multispace1,
        tag("from"),
        multispace1,
        identifier,
    )
        .map(|(coords, _, _, _, reference)| (coords.0, coords.1, reference))
        .parse(input)
}

fn between(input: &str) -> IResult<&str, (String, String)> {
    preceded(
        (tag("between"), multispace1),
        separated_pair(
            identifier,
            (multispace1, tag("and"), multispace1),
            identifier,
        ),
    )
    .parse(input)
}

fn parse_position(input: &str) -> IResult<&str, (String, Position)> {
    (
        identifier,
        (multispace1, tag("is"), multispace1),
        alt((
            at.map(|(x, y)| Position::At { x, y }),
            from.map(|(dx, dy, reference)| Position::From {
                dx,
                dy,
                reference,
            }),
            between.map(|(first, second)| Position::Between { first, second }),
        )),
    )
        .map(|(name, _, position)| (name, position))
        .parse(input)
}

fn parse_positions(input: &str) -> IResult<&str, Vec<(String, Position)>> {
    separated_list1(line_ending, parse_position).parse(input)
}

fn resolve_coordinate(
    name: String,
    lookup: &mut HashMap<String, Position>,
) -> (i32, i32) {
    let position = lookup.get(&name).unwrap().clone();

    let (x, y) = match position {
        Position::At { x, y } => (x, y),
        Position::From { dx, dy, reference } => {
            let (x, y) = resolve_coordinate(reference, lookup);
            (x + dx, y + dy)
        }
        Position::Between { first, second } => {
            let (x1, y1) = resolve_coordinate(first, lookup);
            let (x2, y2) = resolve_coordinate(second, lookup);

            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    };

    lookup.insert(name, Position::At { x, y });

    (x, y)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, positions) = parse_positions(input).unwrap();

    let mut positions: HashMap<String, Position> =
        positions.into_iter().collect();

    let (x, y) = resolve_coordinate("SHOVEL".to_string(), &mut positions);

    Ok(format!("{},{}", x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!("10185,13797", process(input)?);
        Ok(())
    }
}
