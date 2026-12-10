use pathfinding::directed::bfs::bfs;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let regions = parse_input(input);

    let result = regions
        .into_iter()
        .map(|region| region.calculate_instructions())
        .product::<usize>();

    Ok(result.to_string())
}

enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl From<u8> for Tile {
    fn from(value: u8) -> Self {
        match value {
            b'.' => Self::Path,
            b'#' => Self::Crystal,
            b'@' => Self::Robot,
            b'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }
}

struct Region {
    tiles: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Region {
    fn calculate_instructions(self) -> usize {
        self.tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| matches!(tile, Tile::Robot))
            .filter_map(|(cell, _)| {
                bfs(
                    &cell,
                    |&cell| {
                        self.neighbours(cell).filter(|&cell| {
                            matches!(
                                self.tiles[cell],
                                Tile::Path | Tile::Shelter
                            )
                        })
                    },
                    |&cell| matches!(self.tiles[cell], Tile::Shelter),
                )
                .map(|path| path.len() - 1)
            })
            .sum()
    }

    fn neighbours(&self, cell: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = (cell % self.width, cell / self.width);

        let mut neighbors = Vec::with_capacity(4);

        if y > 0 {
            neighbors.push(cell - self.width);
        }

        if y + 1 < self.height {
            neighbors.push(cell + self.width);
        }

        if x > 0 {
            neighbors.push(cell - 1);
        }

        if x + 1 < self.width {
            neighbors.push(cell + 1);
        }

        neighbors.into_iter()
    }
}

fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| {
            let lines = region.lines().collect::<Vec<_>>();

            let tiles = lines
                .iter()
                .flat_map(|line| line.bytes().map(Tile::from))
                .collect();

            Region {
                tiles,
                width: lines[0].len(),
                height: lines.len(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!("48384", process(input)?);
        Ok(())
    }
}
