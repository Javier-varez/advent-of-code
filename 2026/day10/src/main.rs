use std::collections::{BTreeSet, HashSet};

use itertools::Itertools;

#[derive(Debug, Clone)]
struct Map {
    data: Vec<char>,
    rows: usize,
    cols: usize,
}

impl Map {
    fn new(data: Vec<String>) -> Self {
        let rows = data.len();
        let cols = data[0].len();
        let data = data.iter().flat_map(|s| s.chars()).collect_vec();
        Self { data, rows, cols }
    }

    fn to_row_col(&self, idx: usize) -> (isize, isize) {
        let row = idx / self.cols;
        let col = idx % self.cols;
        (row as isize, col as isize)
    }

    fn index_for(&self, (row, col): (isize, isize)) -> usize {
        row as usize * self.cols + col as usize
    }

    fn find_robots(&self) -> Vec<(isize, isize)> {
        self.data
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '@')
            .map(|(idx, _)| self.to_row_col(idx))
            .collect_vec()
    }

    fn at(&self, (row, col): (isize, isize)) -> char {
        if row < 0 || row >= self.rows as isize || col < 0 || col >= self.cols as isize {
            return '#';
        }
        let idx = self.index_for((row, col));
        self.data[idx]
    }

    fn valid_next_step_for(&self, pos: (isize, isize)) -> Vec<(isize, isize)> {
        let (row, col) = pos;
        let candidates = [
            (row - 1, col),
            (row + 1, col),
            (row, col - 1),
            (row, col + 1),
        ];

        candidates
            .into_iter()
            .filter(|coord| self.at(*coord) != '#')
            .collect_vec()
    }

    fn solve_for_robot(&self, start: (isize, isize)) -> usize {
        let mut visited = HashSet::new();
        visited.insert(start);

        let mut pending = BTreeSet::new();
        pending.insert((0, start));

        while let Some((count, cur)) = pending.pop_first() {
            if self.at(cur) == 'S' {
                return count;
            }

            let next_steps = self
                .valid_next_step_for(cur)
                .into_iter()
                .filter(|p| !visited.contains(p));

            for next_pos in next_steps {
                pending.insert((count + 1, next_pos));
            }
        }

        unreachable!()
    }

    pub fn solve(&self) -> usize {
        let robots = self.find_robots();

        robots
            .into_iter()
            .map(|robot| self.solve_for_robot(robot))
            .sum()
    }
}

fn read_maps(lines: impl Iterator<Item = String>) -> Vec<Map> {
    lines
        .chunk_by(|v| !v.trim().is_empty())
        .into_iter()
        .filter_map(|(not_empty, group)| not_empty.then_some(group.into_iter().collect_vec()))
        .map(Map::new)
        .collect_vec()
}

fn part1(maps: &[Map]) -> usize {
    maps.iter().map(|map| map.solve()).product()
}

fn main() {
    let maps = read_maps(std::io::stdin().lines().map(|l| l.unwrap()));
    let solution = part1(&maps);

    println!("solution: {solution}");
}
