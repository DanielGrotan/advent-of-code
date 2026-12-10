use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    West,
    East,
    North,
    South,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::West, Dir::East, Dir::North, Dir::South];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Ground,
    Vertical,
    Horizontal,
    NorthEast,
    NorthWest,
    SouthWest,
    SouthEast,
    Blocked,
}

impl Tile {
    const PIPES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::NorthEast,
        Tile::NorthWest,
        Tile::SouthWest,
        Tile::SouthEast,
    ];

    fn from_byte(byte: u8) -> Self {
        match byte {
            b'.' => Tile::Ground,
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

    fn exits(self) -> Option<[Dir; 2]> {
        match self {
            Tile::Vertical => Some([Dir::North, Dir::South]),
            Tile::Horizontal => Some([Dir::West, Dir::East]),
            Tile::NorthEast => Some([Dir::North, Dir::East]),
            Tile::NorthWest => Some([Dir::North, Dir::West]),
            Tile::SouthWest => Some([Dir::South, Dir::West]),
            Tile::SouthEast => Some([Dir::South, Dir::East]),
            _ => None,
        }
    }

    fn from_exits(first: Dir, second: Dir) -> Option<Self> {
        Tile::PIPES.into_iter().find(|tile| {
            first != second
                && tile.exits().is_some_and(|exits| {
                    exits.contains(&first) && exits.contains(&second)
                })
        })
    }

    fn weight(self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::SouthEast => 5,
            Tile::SouthWest => 7,
            Tile::NorthEast => 11,
            Tile::NorthWest => 13,
            _ => 0,
        }
    }
}

#[derive(Clone)]
struct State {
    edges: Vec<Option<bool>>,
    other_end: Vec<usize>,
    on: usize,
}

struct Board {
    tiles: Vec<Tile>,
    width: usize,
    height: usize,
    cell_count: usize,
    total: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let rows = input
            .lines()
            .map(|line| line.bytes().map(Tile::from_byte).collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let width = rows[0].len();
        let height = rows.len();

        let tiles = rows.concat();
        let total = tiles.iter().filter(|&&tile| tile != Tile::Blocked).count();

        Board {
            cell_count: tiles.len(),
            tiles,
            width,
            height,
            total,
        }
    }

    fn neighbor(&self, cell: usize, dir: Dir) -> Option<usize> {
        let (column, row) = (cell % self.width, cell / self.width);

        match dir {
            Dir::East => (column + 1 < self.width).then_some(cell + 1),
            Dir::West => (column > 0).then(|| cell - 1),
            Dir::South => (row + 1 < self.height).then(|| cell + self.width),
            Dir::North => (row > 0).then(|| cell - self.width),
        }
    }

    fn edge_id(&self, cell: usize, dir: Dir) -> Option<usize> {
        match dir {
            Dir::East => self.neighbor(cell, dir).map(|_| cell),
            Dir::South => {
                self.neighbor(cell, dir).map(|_| self.cell_count + cell)
            }
            Dir::West => self.neighbor(cell, dir),
            Dir::North => self
                .neighbor(cell, dir)
                .map(|neighbor_cell| self.cell_count + neighbor_cell),
        }
    }

    fn edge_ends(&self, edge_id: usize) -> (usize, usize) {
        if edge_id < self.cell_count {
            (edge_id, edge_id + 1)
        } else {
            let top = edge_id - self.cell_count;
            (top, top + self.width)
        }
    }

    fn degree(&self, state: &State, cell: usize) -> usize {
        Dir::ALL
            .into_iter()
            .filter_map(|dir| self.edge_id(cell, dir))
            .filter(|&edge_id| state.edges[edge_id] == Some(true))
            .count()
    }

    fn set(
        &self,
        state: &mut State,
        edge_id: usize,
        value: bool,
        queue: &mut VecDeque<usize>,
    ) -> bool {
        if let Some(existing) = state.edges[edge_id] {
            return existing == value;
        }

        let (cell_a, cell_b) = self.edge_ends(edge_id);
        queue.push_back(cell_a);
        queue.push_back(cell_b);

        if !value {
            state.edges[edge_id] = Some(false);
            return true;
        }

        if self.degree(state, cell_a) >= 2 || self.degree(state, cell_b) >= 2 {
            return false;
        }

        let (end_a, end_b) = (state.other_end[cell_a], state.other_end[cell_b]);

        if end_a == cell_b {
            if state.on + 1 != self.total {
                return false;
            }

            state.edges[edge_id] = Some(true);
            state.on += 1;

            return true;
        }

        state.other_end[end_a] = end_b;
        state.other_end[end_b] = end_a;
        state.edges[edge_id] = Some(true);
        state.on += 1;

        if state.on != self.total - 1 {
            for dir in Dir::ALL {
                if self.neighbor(end_a, dir) == Some(end_b) {
                    let closing_edge = self.edge_id(end_a, dir).unwrap();

                    if state.edges[closing_edge].is_none() {
                        state.edges[closing_edge] = Some(false);
                        queue.push_back(end_a);
                        queue.push_back(end_b);
                    }
                }
            }
        }

        true
    }

    fn check_cell(
        &self,
        state: &mut State,
        cell: usize,
        queue: &mut VecDeque<usize>,
    ) -> bool {
        let mut on_count = 0;
        let mut unknown_edges = [0usize; 4];
        let mut unknown_count = 0;

        for dir in Dir::ALL {
            if let Some(edge_id) = self.edge_id(cell, dir) {
                match state.edges[edge_id] {
                    Some(true) => on_count += 1,
                    None => {
                        unknown_edges[unknown_count] = edge_id;
                        unknown_count += 1;
                    }
                    Some(false) => {}
                }
            }
        }

        if on_count > 2 || on_count + unknown_count < 2 {
            return false;
        }

        if unknown_count > 0 && (on_count == 2 || on_count + unknown_count == 2)
        {
            let value = on_count + unknown_count == 2 && on_count < 2;

            for &edge_id in &unknown_edges[..unknown_count] {
                if !self.set(state, edge_id, value, queue) {
                    return false;
                }
            }
        }

        true
    }

    fn propagate(
        &self,
        state: &mut State,
        queue: &mut VecDeque<usize>,
    ) -> bool {
        while let Some(cell) = queue.pop_front() {
            if self.tiles[cell] != Tile::Blocked
                && !self.check_cell(state, cell, queue)
            {
                return false;
            }
        }

        true
    }

    fn initial_state(&self) -> State {
        let mut state = State {
            edges: vec![Some(false); 2 * self.cell_count],
            other_end: (0..self.cell_count).collect(),
            on: 0,
        };

        for cell in 0..self.cell_count {
            if self.tiles[cell] == Tile::Blocked {
                continue;
            }

            for dir in Dir::ALL {
                if let (Some(edge_id), Some(neighbor_cell)) =
                    (self.edge_id(cell, dir), self.neighbor(cell, dir))
                {
                    if self.tiles[neighbor_cell] != Tile::Blocked {
                        state.edges[edge_id] = None;
                    }
                }
            }
        }

        let mut queue = VecDeque::new();

        for cell in 0..self.cell_count {
            let Some(exits) = self.tiles[cell].exits() else {
                continue;
            };

            for dir in Dir::ALL {
                if let Some(edge_id) = self.edge_id(cell, dir) {
                    self.set(
                        &mut state,
                        edge_id,
                        exits.contains(&dir),
                        &mut queue,
                    );
                }
            }
        }

        queue.extend(0..self.cell_count);
        self.propagate(&mut state, &mut queue);

        state
    }

    fn pick_edge(&self, state: &State) -> Option<usize> {
        let mut best: Option<(usize, usize, usize)> = None;

        for cell in 0..self.cell_count {
            if self.tiles[cell] == Tile::Blocked {
                continue;
            }

            let mut on_count = 0;
            let mut unknown_count = 0;
            let mut first_unknown = None;

            for dir in Dir::ALL {
                if let Some(edge_id) = self.edge_id(cell, dir) {
                    match state.edges[edge_id] {
                        Some(true) => on_count += 1,
                        None => {
                            unknown_count += 1;
                            first_unknown.get_or_insert(edge_id);
                        }
                        Some(false) => {}
                    }
                }
            }

            if let Some(edge_id) = first_unknown {
                let key = (on_count + unknown_count, 2 - on_count, edge_id);

                if best.is_none_or(|current| {
                    (key.0, key.1) < (current.0, current.1)
                }) {
                    best = Some(key);
                }
            }
        }

        best.map(|(_, _, edge_id)| edge_id)
    }

    fn search(&self, state: State) -> Option<State> {
        if state.on == self.total {
            return Some(state);
        }

        let edge_id = self.pick_edge(&state)?;

        for value in [true, false] {
            let mut next = state.clone();
            let mut queue = VecDeque::new();

            if self.set(&mut next, edge_id, value, &mut queue)
                && self.propagate(&mut next, &mut queue)
            {
                if let Some(done) = self.search(next) {
                    return Some(done);
                }
            }
        }

        None
    }

    fn score(&self, state: &State) -> usize {
        (0..self.cell_count)
            .filter(|&cell| self.tiles[cell] != Tile::Blocked)
            .map(|cell| {
                let exits = Dir::ALL
                    .into_iter()
                    .filter(|&dir| {
                        self.edge_id(cell, dir).is_some_and(|edge_id| {
                            state.edges[edge_id] == Some(true)
                        })
                    })
                    .collect::<Vec<_>>();

                let tile = Tile::from_exits(exits[0], exits[1]).unwrap();
                let (column, row) = (cell % self.width, cell / self.width);

                tile.weight() * (1 + row + 1000 * column)
            })
            .sum()
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let board = Board::parse(input);

    let solved = board
        .search(board.initial_state())
        .expect("valid input has a solution");

    Ok(board.score(&solved).to_string())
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
        "662985"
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
        "2663193"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
