use nom::{
    IResult, Parser,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::opt,
    sequence::delimited,
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, (seed, start, length)) = parse_input(input).unwrap();

    let mut current = seed.to_string();
    let mut n = 1;

    while current.len() < start + length - 1 {
        let extension: Vec<u8> =
            current.bytes().skip(n - 1).take(n).rev().collect();

        current.push_str(str::from_utf8(&extension).unwrap());
        n += 1;
    }

    Ok(current.chars().skip(start - 1).take(length).collect())
}

fn parse_input(input: &str) -> IResult<&str, (&str, usize, usize)> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(tag("Password start: "), complete::usize, line_ending),
        delimited(tag("Password length: "), complete::usize, opt(line_ending)),
    )
        .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("dceacbed", process(input)?);
        Ok(())
    }
}
