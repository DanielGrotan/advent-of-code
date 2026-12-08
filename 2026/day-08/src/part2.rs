use nom::{
    IResult, Parser,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::opt,
    sequence::delimited,
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, (seed, mut start, length)) = parse_input(input).unwrap();

    start += 100000000000000;

    Ok((start - 1..start + length - 1)
        .map(|i| char_at(seed.as_bytes(), i) as char)
        .collect())
}

fn parse_input(input: &str) -> IResult<&str, (&str, usize, usize)> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(tag("Password start: "), complete::usize, line_ending),
        delimited(tag("Password length: "), complete::usize, opt(line_ending)),
    )
        .parse(input)
}

fn char_at(seed: &[u8], mut index: usize) -> u8 {
    let seed_len = seed.len();

    while index >= seed_len {
        let generated_index = index - seed_len;

        let iteration =
            (((8 * generated_index + 1) as f64).sqrt() as usize + 1) / 2;

        let offset_within_iteration =
            generated_index - iteration * (iteration - 1) / 2;

        index = 2 * iteration - 2 - offset_within_iteration;
    }

    seed[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("edebcaac", process(input)?);
        Ok(())
    }
}
