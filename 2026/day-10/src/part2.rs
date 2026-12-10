use std::collections::VecDeque;

use pathfinding::directed::astar::astar;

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

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

struct Region {
    tiles: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Region {
    fn calculate_instructions(self) -> usize {
        let robots = self
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, t)| matches!(t, Tile::Robot))
            .map(|(cell, _)| cell)
            .collect::<Vec<_>>();

        let dist = self.distances_to_shelter();

        astar(
            &robots,
            |state| {
                self.next_states(state)
                    .map(|next| (next, 1usize))
                    .collect::<Vec<_>>()
            },
            |state| {
                state
                    .iter()
                    .map(|&cell| dist[cell].unwrap())
                    .max()
                    .unwrap_or(0)
            },
            |state| {
                state
                    .iter()
                    .all(|&c| matches!(self.tiles[c], Tile::Shelter))
            },
        )
        .map(|(_, cost)| cost)
        .unwrap()
    }

    fn distances_to_shelter(&self) -> Vec<Option<usize>> {
        let mut dist = vec![None; self.tiles.len()];
        let mut queue = VecDeque::new();

        for (cell, tile) in self.tiles.iter().enumerate() {
            if matches!(tile, Tile::Shelter) {
                dist[cell] = Some(0);
                queue.push_back(cell);
            }
        }

        while let Some(cell) = queue.pop_front() {
            let d = dist[cell].unwrap();

            for dir in DIRS {
                let next = self.step(cell, dir);
                if next != cell && dist[next].is_none() {
                    dist[next] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }

        dist
    }

    fn next_states<'a>(
        &'a self,
        cells: &'a [usize],
    ) -> impl Iterator<Item = Vec<usize>> + 'a {
        DIRS.into_iter()
            .map(|dir| self.apply_movement(cells, dir))
            .filter(move |next| next.as_slice() != cells)
    }

    fn apply_movement(&self, cells: &[usize], dir: Dir) -> Vec<usize> {
        cells.iter().map(|&cell| self.step(cell, dir)).collect()
    }

    fn step(&self, cell: usize, dir: Dir) -> usize {
        let (x, y) = (cell % self.width, cell / self.width);

        let destination = match dir {
            Dir::Up if y > 0 => Some(cell - self.width),
            Dir::Down if y + 1 < self.height => Some(cell + self.width),
            Dir::Left if x > 0 => Some(cell - 1),
            Dir::Right if x + 1 < self.width => Some(cell + 1),
            _ => None,
        };

        match destination {
            Some(next) if !matches!(self.tiles[next], Tile::Crystal) => next,
            _ => cell,
        }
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
        assert_eq!("11424", process(input)?);
        Ok(())
    }
}
