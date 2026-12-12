use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use glam::IVec2;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{alphanumeric1, anychar, line_ending, one_of},
    multi::{count, many1, separated_list1},
    sequence::{delimited, separated_pair},
};

#[derive(Debug)]
enum Tile {
    Wall,
    Empty,
}

#[derive(Debug)]
struct Room<'a> {
    recursive: Vec<&'a str>,
    mundane: Vec<Vec<Tile>>,
}

impl Room<'_> {
    fn is_open(&self, p: IVec2) -> bool {
        if p.x < 0 || p.y < 0 {
            return false;
        }

        matches!(
            self.mundane
                .get(p.y as usize)
                .and_then(|row| row.get(p.x as usize)),
            Some(Tile::Empty)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    fn delta(self) -> IVec2 {
        match self {
            Dir::North => IVec2::NEG_Y,
            Dir::East => IVec2::X,
            Dir::South => IVec2::Y,
            Dir::West => IVec2::NEG_X,
        }
    }

    fn opposite(self) -> Self {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }

    fn entrance(self, size: i32) -> IVec2 {
        let mid = size / 2;
        let last = size - 1;
        match self {
            Dir::North => IVec2::new(mid, 0),
            Dir::East => IVec2::new(last, mid),
            Dir::South => IVec2::new(mid, last),
            Dir::West => IVec2::new(0, mid),
        }
    }

    fn on_edge(self, cell: IVec2, n: i32) -> bool {
        match self {
            Dir::North => cell.y == 0,
            Dir::East => cell.x == n - 1,
            Dir::South => cell.y == n - 1,
            Dir::West => cell.x == 0,
        }
    }

    fn along(self, cell: IVec2) -> i32 {
        match self {
            Dir::North | Dir::South => cell.x,
            Dir::East | Dir::West => cell.y,
        }
    }

    fn cell_at(self, along: i32, n: i32) -> IVec2 {
        match self {
            Dir::North => IVec2::new(along, 0),
            Dir::East => IVec2::new(n - 1, along),
            Dir::South => IVec2::new(along, n - 1),
            Dir::West => IVec2::new(0, along),
        }
    }
}

type Entrance = (u8, u64);

struct Level {
    e: u64,
    edges: HashMap<Entrance, Vec<(Entrance, u64)>>,
}

impl Level {
    fn from(&self, ent: Entrance) -> &[(Entrance, u64)] {
        self.edges.get(&ent).map_or(&[], |v| v.as_slice())
    }
}

type Node = (u32, u8, u64);

fn tile(input: &str) -> IResult<&str, Tile> {
    one_of("#.")
        .map(|c| match c {
            '#' => Tile::Wall,
            '.' => Tile::Empty,
            _ => unreachable!(),
        })
        .parse(input)
}

fn room<'a>(input: &'a str) -> IResult<&'a str, Room<'a>> {
    separated_pair(
        separated_list1(line_ending, alphanumeric1),
        count(line_ending, 2),
        separated_list1(line_ending, many1(tile)),
    )
    .map(|(recursive, mundane)| Room { recursive, mundane })
    .parse(input)
}

fn room_section<'a>(input: &'a str) -> IResult<&'a str, (char, Room<'a>)> {
    separated_pair(
        delimited(tag("Room \""), anychar, tag("\":")),
        count(line_ending, 2),
        room,
    )
    .parse(input)
}

fn parse_input<'a>(input: &'a str) -> IResult<&'a str, Vec<(char, Room<'a>)>> {
    separated_list1(count(line_ending, 3), room_section).parse(input)
}

fn base_level(room: &Room) -> Level {
    let size = room.mundane.len() as i32;
    let mut edges = HashMap::new();

    for from in Dir::ALL {
        let start = from.entrance(size);

        let mut dist: HashMap<IVec2, u64> = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(pos) = queue.pop_front() {
            let d = dist[&pos];

            for dir in Dir::ALL {
                let next = pos + dir.delta();

                if room.is_open(next) && !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }

        let out: Vec<(Entrance, u64)> = Dir::ALL
            .into_iter()
            .filter(|&t| t != from)
            .filter_map(|to| {
                dist.get(&to.entrance(size)).map(|&d| ((to as u8, 0), d))
            })
            .collect();

        if !out.is_empty() {
            edges.insert((from as u8, 0), out);
        }
    }

    Level { e: 1, edges }
}

fn expand(room: &Room, prev: &HashMap<char, Level>, sources: &[Dir]) -> Level {
    let n = room.recursive.len() as i32;

    let ep = prev.values().next().unwrap().e;
    let e = n as u64 * ep;

    let in_grid = |p: IVec2| p.x >= 0 && p.y >= 0 && p.x < n && p.y < n;
    let cell_index = |p: IVec2| (p.y * n + p.x) as u32;
    let cell_of = |c: u32| IVec2::new(c as i32 % n, c as i32 / n);

    let grid: Vec<&Level> = room
        .recursive
        .iter()
        .flat_map(|row| row.chars().map(|c| &prev[&c]))
        .collect();

    let mut edges: HashMap<Entrance, Vec<(Entrance, u64)>> = HashMap::new();
    let mut dist: HashMap<Node, u64> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u64, Node)>> = BinaryHeap::new();

    for &from in sources {
        for along in 0..n {
            let cell = from.cell_at(along, n);
            let sub = grid[cell_index(cell) as usize];
            let idxs: Vec<u64> = sub
                .edges
                .keys()
                .filter(|k| k.0 == from as u8)
                .map(|k| k.1)
                .collect();

            for i in idxs {
                dist.clear();
                heap.clear();

                let start: Node = (cell_index(cell), from as u8, i);
                dist.insert(start, 0);
                heap.push(Reverse((0, start)));

                while let Some(Reverse((dd, node))) = heap.pop() {
                    if dd > dist[&node] {
                        continue;
                    }

                    let (c, d, i) = node;
                    let cell = cell_of(c);
                    let dir = Dir::ALL[d as usize];

                    let mut relax = |next: Node, cost: u64| {
                        if dist.get(&next).is_none_or(|&old| cost < old) {
                            dist.insert(next, cost);
                            heap.push(Reverse((cost, next)));
                        }
                    };

                    for &((d2, j), w) in grid[c as usize].from((d, i)) {
                        relax((c, d2, j), dd + w);
                    }

                    let next = cell + dir.delta();
                    if in_grid(next) {
                        relax(
                            (cell_index(next), dir.opposite() as u8, i),
                            dd + 1,
                        );
                    }
                }

                let me: Entrance = (from as u8, along as u64 * ep + i);
                let out: Vec<(Entrance, u64)> = dist
                    .iter()
                    .filter_map(|(&(c, d, i), &cost)| {
                        let dir = Dir::ALL[d as usize];
                        let cell = cell_of(c);
                        let target = (d, dir.along(cell) as u64 * ep + i);

                        (dir.on_edge(cell, n) && target != me)
                            .then_some((target, cost))
                    })
                    .collect();

                if !out.is_empty() {
                    edges.insert(me, out);
                }
            }
        }
    }

    Level { e, edges }
}

fn west_to_east(level: &Level) -> u64 {
    level
        .edges
        .iter()
        .filter(|(from, _)| from.0 == Dir::West as u8)
        .flat_map(|(_, out)| out.iter())
        .filter(|((side, _), _)| *side == Dir::East as u8)
        .map(|&(_, cost)| cost)
        .min()
        .unwrap()
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, rooms) = parse_input(input).unwrap();

    let rooms: HashMap<char, Room> = rooms.into_iter().collect();

    let mut levels: HashMap<char, Level> = rooms
        .iter()
        .map(|(&name, room)| (name, base_level(room)))
        .collect();

    for _ in 1..=8 {
        levels = rooms
            .iter()
            .map(|(&name, room)| (name, expand(room, &levels, &Dir::ALL)))
            .collect();
    }

    let top = expand(&rooms[&'T'], &levels, &[Dir::West]);
    let answer = west_to_east(&top);

    Ok(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
        assert_eq!("19472200", process(input)?);
        Ok(())
    }
}
