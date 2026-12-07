use std::{
    collections::{BTreeSet, HashMap},
    iter::once,
};

use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::{complete::take_while1, tag},
    character::complete::{self, line_ending, multispace1},
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use z3::{
    Solver,
    ast::{Ast, Real},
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

type Coordinate = (i64, i64);
type Constraints = HashMap<String, Vec<Position>>;

fn solve(constraints: &Constraints, target: &str) -> Coordinate {
    let names: BTreeSet<String> = constraints
        .iter()
        .flat_map(|(name, positions)| {
            once(name.clone()).chain(positions.iter().flat_map(|position| {
                match position {
                    Position::At { .. } => vec![],
                    Position::From { reference, .. } => {
                        vec![reference.clone()]
                    }
                    Position::Between { first, second } => {
                        vec![first.clone(), second.clone()]
                    }
                }
            }))
        })
        .collect();

    let variables: HashMap<String, (Real, Real)> = names
        .iter()
        .map(|name| {
            (
                name.clone(),
                (
                    Real::new_const(format!("x_{name}")),
                    Real::new_const(format!("y_{name}")),
                ),
            )
        })
        .collect();

    let solver = Solver::new();

    constraints.iter().for_each(|(name, positions)| {
        let (x, y) = &variables[name];

        positions.iter().for_each(|position| match position {
            Position::At { x: px, y: py } => {
                solver.assert(x.eq(Real::from_rational(*px as i64, 1)));
                solver.assert(y.eq(Real::from_rational(*py as i64, 1)));
            }
            Position::From { dx, dy, reference } => {
                let (rx, ry) = &variables[reference];

                let dx = Real::from_rational(*dx as i64, 1);
                let dy = Real::from_rational(*dy as i64, 1);

                solver.assert(x.eq(&Real::add(&[rx, &dx])));
                solver.assert(y.eq(&Real::add(&[ry, &dy])));
            }
            Position::Between { first, second } => {
                let (ax, ay) = &variables[first];
                let (bx, by) = &variables[second];

                let two = Real::from_rational(2, 1);

                solver.assert(Real::mul(&[x, &two]).eq(&Real::add(&[ax, bx])));

                solver.assert(Real::mul(&[y, &two]).eq(Real::add(&[ay, by])));
            }
        });
    });

    solver.check();

    let model = solver.get_model().unwrap();
    let (x, y) = &variables[target];

    let x = model
        .eval(x, true)
        .unwrap()
        .to_int()
        .simplify()
        .as_i64()
        .unwrap();

    let y = model
        .eval(y, true)
        .unwrap()
        .to_int()
        .simplify()
        .as_i64()
        .unwrap();

    (x, y)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, positions) = parse_positions(input).unwrap();

    let constraints: HashMap<String, Vec<Position>> =
        positions.into_iter().into_group_map();

    let (x, y) = solve(&constraints, "X");

    Ok(format!("{},{}", x, y))
}
