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
    Add(i128, Option<Condition>),
    Subtract(i128, Option<Condition>),
}

#[derive(Clone, Debug)]
enum Condition {
    Less(i128),
    Greater(i128),
}

fn condition(input: &str) -> IResult<&str, Condition> {
    preceded(
        tag(" if acc"),
        alt((
            (tag(" < "), complete::i128).map(|(_, y)| Condition::Less(y)),
            (tag(" > "), complete::i128).map(|(_, y)| Condition::Greater(y)),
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
                (tag("acc + "), complete::i128, opt(condition))
                    .map(|(_, x, cond)| Stmt::Add(x, cond)),
                (complete::i128, tag(" - acc"), opt(condition))
                    .map(|(x, _, cond)| Stmt::Subtract(x, cond)),
            )),
        ),
    )
    .parse(input)
}

type Interval = (i128, i128);

fn clip(output: &mut Vec<Interval>, (lo, hi): Interval, min: i128, max: i128) {
    let lo = lo.max(min);
    let hi = hi.min(max);

    if lo <= hi {
        output.push((lo, hi));
    }
}

fn normalize(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable_by_key(|(lo, _)| *lo);

    let mut result: Vec<Interval> = Vec::new();

    for (lo, hi) in intervals {
        if let Some(last) = result.last_mut()
            && lo <= last.1.saturating_add(1)
        {
            last.1 = last.1.max(hi);
        } else {
            result.push((lo, hi));
        }
    }

    result
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, statements) = parse_input(input).unwrap();

    let mut intervals = vec![(2026, 2026)];

    for stmt in statements.iter().rev() {
        let mut previous = Vec::new();

        for &(lo, hi) in &intervals {
            let (rev_lo, rev_hi) = match stmt {
                Stmt::Add(y, _) => (lo - y, hi - y),
                Stmt::Subtract(y, _) => (y - hi, y - lo),
            };

            match stmt {
                Stmt::Add(_, None) | Stmt::Subtract(_, None) => {
                    previous.push((rev_lo, rev_hi));
                }

                Stmt::Add(_, Some(Condition::Less(y)))
                | Stmt::Subtract(_, Some(Condition::Less(y))) => {
                    clip(&mut previous, (rev_lo, rev_hi), i128::MIN, y - 1);

                    clip(&mut previous, (lo, hi), *y, i128::MAX);
                }

                Stmt::Add(_, Some(Condition::Greater(y)))
                | Stmt::Subtract(_, Some(Condition::Greater(y))) => {
                    clip(&mut previous, (rev_lo, rev_hi), y + 1, i128::MAX);

                    clip(&mut previous, (lo, hi), i128::MIN, *y);
                }
            }
        }

        intervals = normalize(previous);
    }

    let total: u128 =
        intervals.iter().map(|(lo, hi)| (hi - lo + 1) as u128).sum();

    Ok(total.to_string())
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
