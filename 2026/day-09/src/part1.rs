use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Damaged,
    Vertical,
    Horizontal,
    NorthEast,
    NorthWest,
    SouthWest,
    SouthEast,
    Blocked,
}

impl Tile {
    fn from_byte(b: u8) -> Self {
        match b {
            b'.' => Tile::Damaged,
            b'|' => Tile::Vertical,
            b'-' => Tile::Horizontal,
            b'L' => Tile::NorthEast,
            b'J' => Tile::NorthWest,
            b'7' => Tile::SouthWest,
            b'F' => Tile::SouthEast,
            b'#' => Tile::Blocked,
            _ => unreachable!(),
        }
    }

    fn connects_east(self) -> bool {
        matches!(self, Tile::Horizontal | Tile::SouthEast | Tile::NorthEast)
    }

    fn connects_west(self) -> bool {
        matches!(self, Tile::Horizontal | Tile::SouthWest | Tile::NorthWest)
    }

    fn connects_south(self) -> bool {
        matches!(self, Tile::Vertical | Tile::SouthEast | Tile::SouthWest)
    }

    fn connects_north(self) -> bool {
        matches!(self, Tile::Vertical | Tile::NorthEast | Tile::NorthWest)
    }

    fn from_openings(
        west: bool,
        east: bool,
        north: bool,
        south: bool,
    ) -> Option<Self> {
        match (west, east, north, south) {
            (false, false, true, true) => Some(Tile::Vertical),
            (true, true, false, false) => Some(Tile::Horizontal),
            (false, true, false, true) => Some(Tile::SouthEast),
            (true, false, false, true) => Some(Tile::SouthWest),
            (false, true, true, false) => Some(Tile::NorthEast),
            (true, false, true, false) => Some(Tile::NorthWest),
            _ => None,
        }
    }

    fn weight(self) -> Option<usize> {
        match self {
            Tile::Vertical => Some(2),
            Tile::Horizontal => Some(3),
            Tile::SouthEast => Some(5),
            Tile::SouthWest => Some(7),
            Tile::NorthEast => Some(11),
            Tile::NorthWest => Some(13),
            _ => None,
        }
    }
}

const WEST: (isize, isize) = (-1, 0);
const EAST: (isize, isize) = (1, 0);
const NORTH: (isize, isize) = (0, -1);
const SOUTH: (isize, isize) = (0, 1);

struct Grid {
    tiles: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let tiles = input
            .lines()
            .map(|line| line.bytes().map(Tile::from_byte).collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let width = tiles[0].len();
        let height = tiles.len();

        Grid {
            tiles,
            width,
            height,
        }
    }

    fn step(
        &self,
        (x, y): (usize, usize),
        (dx, dy): (isize, isize),
    ) -> Option<(usize, usize)> {
        let nx = x.checked_add_signed(dx)?;
        let ny = y.checked_add_signed(dy)?;
        (nx < self.width && ny < self.height).then_some((nx, ny))
    }

    fn neighbor(
        &self,
        pos: (usize, usize),
        dir: (isize, isize),
    ) -> Option<Tile> {
        self.step(pos, dir).map(|(x, y)| self.tiles[y][x])
    }

    fn positions(&self) -> impl Iterator<Item = ((usize, usize), Tile)> + '_ {
        self.tiles.iter().enumerate().flat_map(|(y, row)| {
            row.iter().enumerate().map(move |(x, &t)| ((x, y), t))
        })
    }
}

fn score((x, y): (usize, usize), tile: Tile) -> usize {
    tile.weight().map_or(0, |w| w * (1 + y + 1000 * x))
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut grid = Grid::parse(input);

    let mut queue = grid
        .positions()
        .filter_map(|(pos, t)| (t == Tile::Damaged).then_some(pos))
        .collect::<VecDeque<_>>();

    let mut print_time: usize =
        grid.positions().map(|(pos, t)| score(pos, t)).sum();

    while let Some(pos) = queue.pop_front() {
        let (x, y) = pos;
        if grid.tiles[y][x] != Tile::Damaged {
            continue;
        }

        let at = |dir| grid.neighbor(pos, dir);

        let left_pipe = at(WEST).is_some_and(Tile::connects_east);
        let right_pipe = at(EAST).is_some_and(Tile::connects_west);
        let above_pipe = at(NORTH).is_some_and(Tile::connects_south);
        let below_pipe = at(SOUTH).is_some_and(Tile::connects_north);

        let left = left_pipe || at(WEST) == Some(Tile::Damaged);
        let right = right_pipe || at(EAST) == Some(Tile::Damaged);
        let above = above_pipe || at(NORTH) == Some(Tile::Damaged);
        let below = below_pipe || at(SOUTH) == Some(Tile::Damaged);

        let Some(trace) =
            Tile::from_openings(left_pipe, right_pipe, above_pipe, below_pipe)
                .or_else(|| Tile::from_openings(left, right, above, below))
        else {
            continue;
        };

        print_time += score(pos, trace);
        grid.tiles[y][x] = trace;

        for dir in [WEST, EAST, NORTH, SOUTH] {
            if let Some(next) = grid.step(pos, dir) {
                if grid.tiles[next.1][next.0] == Tile::Damaged {
                    queue.push_back(next);
                }
            }
        }
    }

    Ok(print_time.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "...#..
......
F...F.
L..7..
......
...#..",
        "290521"
    )]
    #[case(
        "...
.#.
...",
        "50104"
    )]
    #[case(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        "1853455"
    )]

    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
