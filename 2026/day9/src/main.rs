use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    fn reciprocal(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn encode(&self) -> char {
        match self {
            Direction::Up => 'u',
            Direction::Down => 'd',
            Direction::Left => 'l',
            Direction::Right => 'r',
        }
    }

    fn try_from_encoded(c: char) -> Option<Self> {
        match c {
            'u' => Some(Direction::Up),
            'd' => Some(Direction::Down),
            'l' => Some(Direction::Left),
            'r' => Some(Direction::Right),
            _ => None,
        }
    }
}

fn direction_pair_to_symbol(pair: [Direction; 2]) -> char {
    if pair.contains(&Direction::Down) && pair.contains(&Direction::Up) {
        return '|';
    }

    if pair.contains(&Direction::Left) && pair.contains(&Direction::Right) {
        return '-';
    }

    if pair.contains(&Direction::Left) && pair.contains(&Direction::Up) {
        return 'J';
    }

    if pair.contains(&Direction::Left) && pair.contains(&Direction::Down) {
        return '7';
    }

    if pair.contains(&Direction::Right) && pair.contains(&Direction::Up) {
        return 'L';
    }

    if pair.contains(&Direction::Right) && pair.contains(&Direction::Down) {
        return 'F';
    }

    unreachable!();
}

#[derive(Debug, Clone, Copy)]
enum Connects {
    No,
    Yes,
    Unknown,
}

struct Map(Vec<Vec<char>>);

impl Map {
    fn width(&self) -> usize {
        self.0[0].len()
    }

    fn height(&self) -> usize {
        self.0.len()
    }

    fn is_valid_coord(&self, row: isize, col: isize) -> bool {
        col >= 0 && col < self.width() as isize && row >= 0 && row < self.height() as isize
    }

    fn at(&self, row: isize, col: isize) -> char {
        if self.is_valid_coord(row, col) {
            self.0[row as usize][col as usize]
        } else {
            '#'
        }
    }

    fn set(&mut self, row: isize, col: isize, c: char) {
        self.0[row as usize][col as usize] = c;
    }

    fn surrounding_items(&self, row: isize, col: isize) -> [Connects; 4] {
        let left = self.at(row, col - 1);
        let up = self.at(row - 1, col);
        let right = self.at(row, col + 1);
        let down = self.at(row + 1, col);

        fn can_connect(c: char, direction: Direction) -> Connects {
            match (c, direction) {
                ('.', _) => Connects::Unknown,
                ('-', Direction::Left | Direction::Right)
                | ('|', Direction::Up | Direction::Down)
                | ('F', Direction::Right | Direction::Down)
                | ('7', Direction::Left | Direction::Down)
                | ('L', Direction::Right | Direction::Up)
                | ('J', Direction::Left | Direction::Up) => Connects::Yes,
                _ => Connects::No,
            }
        }

        [
            can_connect(left, Direction::Right),
            can_connect(up, Direction::Down),
            can_connect(right, Direction::Left),
            can_connect(down, Direction::Up),
        ]
    }

    fn deduce_once(&mut self) -> bool {
        let mut deduced_any = false;
        for row in 0..self.height() as isize {
            for col in 0..self.width() as isize {
                if let Some(deduced) = deduce(self, row, col) {
                    deduced_any = true;
                    self.set(row, col, deduced);
                }
            }
        }
        deduced_any
    }

    fn deduce_all(&mut self) {
        while self.deduce_once() {}
    }

    fn print(&self) {
        for row in 0..self.height() as isize {
            for col in 0..self.width() as isize {
                print!("{}", self.at(row, col));
            }
            println!();
        }
    }

    fn grade(&self) -> usize {
        self.0
            .iter()
            .enumerate()
            .flat_map(move |(row, content)| {
                content
                    .iter()
                    .enumerate()
                    .map(move |(col, c)| self.movement_time(row, col) * trace_time(*c))
            })
            .sum()
    }

    fn movement_time(&self, row: usize, col: usize) -> usize {
        1 + row + col * 1000
    }

    fn validate(&self) -> bool {
        for row in 0..self.height() {
            for col in 0..self.width() {
                let (row, col) = (row as isize, col as isize);

                let value = self.at(row, col);
                for dir in guaranteed_moves(value) {
                    let Some((nrow, ncol)) = self.move_by_dir(row, col, dir) else {
                        return false;
                    };

                    let target_moves = allowed_moves(self.at(nrow, ncol));
                    if !target_moves.contains(&dir.reciprocal()) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn can_finish_from(
        &self,
        nrow: isize,
        ncol: isize,
        start_row: isize,
        start_col: isize,
        tiles_left: usize,
        visited: &HashSet<(isize, isize)>,
    ) -> bool {
        if nrow == start_row && ncol == start_col {
            // Loop is closed!
            return true;
        }

        let index = |r: isize, c: isize| r as usize * self.width() + c as usize;
        let mut seen = vec![false; self.width() * self.height()];
        for &(row, col) in visited {
            seen[index(row, col)] = true;
        }
        let mut pending = vec![(nrow, ncol)];
        let mut reachable = 0;
        while let Some((r, c)) = pending.pop() {
            for dir in allowed_moves(self.at(r, c)) {
                let Some((nr, nc)) = self.move_by_dir(r, c, dir) else {
                    continue;
                };
                let i = index(nr, nc);
                if seen[i] || !allowed_moves(self.at(nr, nc)).contains(&dir.reciprocal()) {
                    continue;
                }
                seen[i] = true;
                reachable += 1;
                if reachable == tiles_left {
                    return true;
                }
                // The start can be reached only as the final step of the loop.
                if nr != start_row || nc != start_col {
                    pending.push((nr, nc));
                }
            }
        }
        false
    }

    fn solve(&mut self) {
        fn solve_one(
            map: &mut Map,
            start_row: isize,
            start_col: isize,
            row: Option<isize>,
            col: Option<isize>,
            remaining: usize,
            total_count: usize,
            visited: &mut HashSet<(isize, isize)>,
        ) -> Result<(), ()> {
            if row.is_some_and(|r| r == start_row) && col.is_some_and(|c| c == start_col) {
                if !map.validate() {
                    return Err(());
                }

                if remaining == 0 {
                    return Ok(());
                } else {
                    return Err(());
                }
            }
            let row = row.unwrap_or(start_row);
            let col = col.unwrap_or(start_col);

            let alternatives = allowed_moves(map.at(row, col));
            'alternatives: for dir in alternatives {
                let Some((nrow, ncol)) = map.move_by_dir(row, col, dir) else {
                    continue;
                };

                if visited.contains(&(nrow, ncol)) {
                    continue;
                }

                let cur_saved = map.at(row, col);
                let target_saved = map.at(nrow, ncol);

                // Check if the target tile can enter from our position. Continue otherwise
                if !allowed_moves(target_saved).contains(&dir.reciprocal()) {
                    continue;
                }

                let mut remaining = remaining;
                if let Some(encoded_dir) = Direction::try_from_encoded(cur_saved) {
                    for nei_dir in [
                        Direction::Up,
                        Direction::Down,
                        Direction::Right,
                        Direction::Left,
                    ] {
                        if let Some((nei_row, nei_col)) = map.move_by_dir(row, col, nei_dir)
                            && guaranteed_moves(map.at(nei_row, nei_col))
                                .contains(&nei_dir.reciprocal())
                            && ![dir, encoded_dir].contains(&nei_dir)
                        {
                            continue 'alternatives;
                        }
                    }

                    map.set(row, col, direction_pair_to_symbol([dir, encoded_dir]));
                    remaining = remaining.saturating_sub(1);
                }

                // If target tile is '.', we need to store one of the known directions now.
                if target_saved == '.' {
                    let encoded_dir = dir.reciprocal().encode();
                    map.set(nrow, ncol, encoded_dir);
                }
                visited.insert((nrow, ncol));

                if map.can_finish_from(
                    nrow,
                    ncol,
                    start_row,
                    start_col,
                    total_count - visited.len(),
                    visited,
                ) && solve_one(
                    map,
                    start_row,
                    start_col,
                    Some(nrow),
                    Some(ncol),
                    remaining,
                    total_count,
                    visited,
                )
                .is_ok()
                {
                    return Ok(());
                }

                visited.remove(&(nrow, ncol));
                map.set(row, col, cur_saved);
                map.set(nrow, ncol, target_saved);
            }

            Err(())
        }

        let unknown_pipes = self
            .0
            .iter()
            .flat_map(|l| l.iter())
            .filter(|c| **c == '.')
            .count();

        let (row, col) = self
            .0
            .iter()
            .enumerate()
            .flat_map(|(r, l)| {
                l.iter()
                    .enumerate()
                    .filter(|(_, v)| matches!(v, '-' | '|' | 'F' | 'J' | 'L' | '7'))
                    .map(move |(c, _)| (r, c))
            })
            .next()
            .unwrap();

        let total_pipes = self.0.iter().flatten().filter(|&&c| c != '#').count();
        let mut visited = HashSet::new();

        solve_one(
            self,
            row as isize,
            col as isize,
            None,
            None,
            unknown_pipes,
            total_pipes,
            &mut visited,
        )
        .unwrap();
    }

    fn move_by_dir(&self, row: isize, col: isize, dir: Direction) -> Option<(isize, isize)> {
        let (drow, dcol) = match dir {
            Direction::Up => (-1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
            Direction::Down => (1, 0),
        };
        let (row, col) = (row + drow, col + dcol);

        self.is_valid_coord(row, col).then_some((row, col))
    }
}

fn guaranteed_moves(c: char) -> Vec<Direction> {
    match c {
        '|' => vec![Direction::Up, Direction::Down],
        '-' => vec![Direction::Left, Direction::Right],
        'F' => vec![Direction::Down, Direction::Right],
        '7' => vec![Direction::Down, Direction::Left],
        'L' => vec![Direction::Up, Direction::Right],
        'J' => vec![Direction::Up, Direction::Left],
        '.' | 'u' | 'd' | 'l' | 'r' => vec![],
        _ => vec![],
    }
}

fn allowed_moves(c: char) -> Vec<Direction> {
    match c {
        '|' => vec![Direction::Up, Direction::Down],
        '-' => vec![Direction::Left, Direction::Right],
        'F' => vec![Direction::Down, Direction::Right],
        '7' => vec![Direction::Down, Direction::Left],
        'L' => vec![Direction::Up, Direction::Right],
        'J' => vec![Direction::Up, Direction::Left],
        '.' | 'u' | 'd' | 'l' | 'r' => vec![
            Direction::Up,
            Direction::Left,
            Direction::Down,
            Direction::Right,
        ],
        _ => vec![],
    }
}

fn trace_time(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn deduce(map: &Map, row: isize, col: isize) -> Option<char> {
    if map.at(row, col) != '.' {
        return None;
    }

    let items = map.surrounding_items(row, col);
    match items {
        // left, up, right, down
        [
            Connects::Yes,
            Connects::No | Connects::Unknown,
            Connects::Yes,
            Connects::No | Connects::Unknown,
        ]
        | [
            Connects::Yes | Connects::Unknown,
            Connects::No,
            Connects::Yes | Connects::Unknown,
            Connects::No,
        ] => Some('-'),
        [
            Connects::No | Connects::Unknown,
            Connects::Yes,
            Connects::No | Connects::Unknown,
            Connects::Yes,
        ]
        | [
            Connects::No,
            Connects::Yes | Connects::Unknown,
            Connects::No,
            Connects::Yes | Connects::Unknown,
        ] => Some('|'),
        [
            Connects::No | Connects::Unknown,
            Connects::No | Connects::Unknown,
            Connects::Yes,
            Connects::Yes,
        ]
        | [
            Connects::No,
            Connects::No,
            Connects::Yes | Connects::Unknown,
            Connects::Yes | Connects::Unknown,
        ] => Some('F'),
        [
            Connects::Yes,
            Connects::Yes,
            Connects::No | Connects::Unknown,
            Connects::No | Connects::Unknown,
        ]
        | [
            Connects::Yes | Connects::Unknown,
            Connects::Yes | Connects::Unknown,
            Connects::No,
            Connects::No,
        ] => Some('J'),
        [
            Connects::Yes,
            Connects::No | Connects::Unknown,
            Connects::No | Connects::Unknown,
            Connects::Yes,
        ]
        | [
            Connects::Yes | Connects::Unknown,
            Connects::No,
            Connects::No,
            Connects::Yes | Connects::Unknown,
        ] => Some('7'),
        [
            Connects::No | Connects::Unknown,
            Connects::Yes,
            Connects::Yes,
            Connects::No | Connects::Unknown,
        ]
        | [
            Connects::No,
            Connects::Yes | Connects::Unknown,
            Connects::Yes | Connects::Unknown,
            Connects::No,
        ] => Some('L'),
        _ => None,
    }
}

fn main() {
    let mut map = Map(std::io::stdin()
        .lines()
        .map(|l| {
            l.unwrap()
                .chars()
                .filter(|v| !v.is_whitespace())
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>());

    map.deduce_all();
    map.print();
    dbg!(map.grade());

    // Stack needs to be kinda large cause my solution is naaaasty
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn_scoped(scope, || map.solve())
            .expect("could not start solver thread")
            .join()
            .expect("solver thread panicked");
    });
    map.print();
    dbg!(map.grade());
}
