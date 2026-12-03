#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let lines: Vec<_> = input.lines().collect();

    let squares: usize = lines
        .iter()
        .enumerate()
        .skip(1)
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .skip(1)
                .filter(|(_, c)| *c == b'#')
                .map(move |(x, _)| (x, y))
        })
        .map(|(x, y)| {
            (1..=x.min(y))
                .filter(|&d| {
                    lines[y].as_bytes().get(x - d) == Some(&b'#')
                        && lines[y - d].as_bytes().get(x) == Some(&b'#')
                        && lines[y - d].as_bytes().get(x - d) == Some(&b'#')
                })
                .count()
        })
        .sum();

    Ok(squares.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        "1"
    )]
    #[case(
        r".#..#
.....
.....
.#..#
.....",
        "1"
    )]
    #[case(
        r".....
.....
.##..
.##..
.....",
        "1"
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        "1"
    )]
    #[case(
        r"#..#
.##.
.##.
#..#",
        "2"
    )]
    #[case(
        r"#...#
.....
..#.#
.....
#.#.#",
        "2"
    )]
    #[case(
        r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        "2"
    )]
    #[case(
        r".##..
.##.#
.....
#.##.
..##.",
        "2"
    )]
    #[case(
        r"#.#.#
.....
#.#.#
.....
#.#.#",
        "5"
    )]
    #[case(
        r"#####
#####
#####
#####
#####",
        "30"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
