use std::collections::{HashMap, HashSet, VecDeque};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, line_ending},
    combinator::opt,
    multi::separated_list1,
    sequence::preceded,
};

#[derive(Debug)]
enum Stmt {
    Add(i64, Option<Condition>),
    Subtract(i64, Option<Condition>),
}

impl Stmt {
    fn reverse(&self, acc: i64) -> (Option<i64>, Option<&Condition>) {
        match self {
            Self::Add(y, condition) => {
                (acc.checked_sub(*y), condition.as_ref())
            }
            Self::Subtract(y, condition) => {
                (y.checked_sub(acc), condition.as_ref())
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Condition {
    Less(i64),
    Greater(i64),
}

impl Condition {
    fn eval(&self, x: i64) -> bool {
        match self {
            Condition::Less(y) => x < *y,
            Condition::Greater(y) => x > *y,
        }
    }
}

fn condition(input: &str) -> IResult<&str, Condition> {
    preceded(
        tag(" if acc"),
        alt((
            (tag(" < "), complete::i64).map(|(_, y)| Condition::Less(y)),
            (tag(" > "), complete::i64).map(|(_, y)| Condition::Greater(y)),
        )),
    )
    .parse(input)
}

fn parse_input(input: &str) -> IResult<&str, Vec<Stmt>> {
    separated_list1(
        line_ending,
        preceded(
            tag("acc = "),
            alt((
                (tag("acc + "), complete::i64, opt(condition))
                    .map(|(_, x, cond)| Stmt::Add(x, cond)),
                (complete::i64, tag(" - acc"), opt(condition))
                    .map(|(x, _, cond)| Stmt::Subtract(x, cond)),
            )),
        ),
    )
    .parse(input)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, statements) = parse_input(input).unwrap();

    let mut states = HashSet::from([2026_i64]);

    for stmt in statements.iter().rev() {
        let mut previous = HashSet::new();

        for acc in states {
            let (old_value, condition) = stmt.reverse(acc);

            // Instruction was executed.
            if let Some(value) = old_value {
                if condition.is_none_or(|c| c.eval(value)) {
                    previous.insert(value);
                }
            }

            // Instruction was skipped.
            if condition.is_some_and(|c| !c.eval(acc)) {
                previous.insert(acc);
            }
        }

        states = previous;
    }

    Ok(states.len().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!("40", process(input)?);
        Ok(())
    }
}
