use std::collections::{HashSet, VecDeque};

use bitvec::bitarr;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::{
        complete::{char, digit1, space1},
        one_of,
    },
    combinator::{map, map_res},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

fn number(input: &str) -> IResult<&str, u64> {
    map_res(digit1, str::parse).parse(input)
}

fn replace(input: &str) -> IResult<&str, Button> {
    map(
        separated_pair(one_of("0123456789"), tag("->"), one_of("0123456789")),
        |(a, b)| Button::Replace { from: a, to: b },
    )
    .parse(input)
}

fn button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            map(tag("oct"), |_| Button::Octal),
            map(tag("bksp"), |_| Button::Backspace),
            preceded(char('*'), map(number, Button::Multiply)),
            preceded(char('/'), map(number, Button::Divide)),
            replace,
            map(number, Button::Append),
        )),
        char(']'),
    )
    .parse(input)
}

fn parse_input(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(space1, button).parse(input)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) = parse_input(input).unwrap();

    let mut visited = bitarr![0; 10_000];
    let mut queue = VecDeque::with_capacity(10_000);

    visited.set(0, true);
    queue.push_back(0);

    let mut sum = 0;

    while let Some(display) = queue.pop_front() {
        sum += display;

        for button in &buttons {
            let next = match button {
                Button::Append(a) => display * 10 + a,
                Button::Multiply(a) => display * a,
                Button::Divide(a) => display / a,
                Button::Replace { from, to } => display
                    .to_string()
                    .replace(*from, &to.to_string())
                    .parse()
                    .unwrap(),
                Button::Octal => format!("{:o}", display).parse().unwrap(),
                Button::Backspace => display / 10,
            };

            if next <= 9999 && !visited[next as usize] {
                visited.set(next as usize, true);
                queue.push_back(next);
            }
        }
    }

    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("35332647", process(input)?);
        Ok(())
    }
}
