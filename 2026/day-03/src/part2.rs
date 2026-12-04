use std::collections::HashSet;

use rayon::prelude::*;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let points: Vec<(i64, i64)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, c)| *c == b'#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();

    let point_set: HashSet<_> = points.iter().copied().collect();

    let squares: usize = points
        .par_iter()
        .enumerate()
        .map(|(i, &a)| {
            points[i + 1..]
                .iter()
                .filter(|&&b| {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let (sx, sy) = (a.0 + b.0, a.1 + b.1);

                    if (sx + dy) % 2 != 0 || (sy - dx) % 2 != 0 {
                        return false;
                    }

                    let c = ((sx + dy) / 2, (sy - dx) / 2);
                    let d = ((sx - dy) / 2, (sy + dx) / 2);

                    let (a, b) = if a < b { (a, b) } else { (b, a) };
                    let (c, d) = if c < d { (c, d) } else { (d, c) };

                    (a, b) < (c, d)
                        && point_set.contains(&c)
                        && point_set.contains(&d)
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
        r".#...
....#
.....
#....
...#.",
        "1"
    )]
    #[case(
        r"..#..
.....
#...#
.....
..#..",
        "1"
    )]
    #[case(
        r"....#..
.......
#......
.......
......#
.......
..#....",
        "1"
    )]
    #[case(
        r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "6"
    )]
    #[case(
        r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "6"
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    )]
    #[case(
        r"#######
#######
#######
#######
#######
#######
#######",
        "196"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
