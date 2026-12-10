#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Up,
    Right,
    Down,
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

    fn at(&self, row: isize, col: isize) -> char {
        if col >= 0 && col < self.width() as isize && row >= 0 && row < self.height() as isize {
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
                if let Some(deduced) = deduce(&self, row, col) {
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
        ] => Some('L'),
        [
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
}
