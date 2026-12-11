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

    fn find_all_by_token(&self, token: char) -> Vec<(isize, isize)> {
        self.data
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == token)
            .map(|(idx, _)| self.to_row_col(idx))
            .collect_vec()
    }

    fn find_robots(&self) -> Vec<(isize, isize)> {
        self.find_all_by_token('@')
    }

    fn at(&self, (row, col): (isize, isize)) -> char {
        if row < 0 || row >= self.rows as isize || col < 0 || col >= self.cols as isize {
            return '#';
        }
        let idx = self.index_for((row, col));
        self.data[idx]
    }

    fn valid_next_steps_for(&self, pos: (isize, isize)) -> Vec<(isize, isize)> {
        let (row, col) = pos;
        let candidates = vec![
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

    fn valid_next_steps_for_all_robots(&self, pos: &[(isize, isize)]) -> Vec<Vec<(isize, isize)>> {
        let options = [(0, -1), (0, 1), (-1, 0), (1, 0)];

        options
            .iter()
            .filter_map(|(drow, dcol)| {
                let next_pos = pos
                    .iter()
                    .map(|(row, col)| {
                        let target_coord = (row + drow, col + dcol);
                        if self.at(target_coord) == '#' {
                            (*row, *col)
                        } else {
                            target_coord
                        }
                    })
                    .collect_vec();

                // Skip if the move does nothing
                (pos != next_pos).then_some(next_pos)
            })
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
            visited.insert(cur);

            let next_steps = self
                .valid_next_steps_for(cur)
                .into_iter()
                .filter(|p| !visited.contains(p));

            for next_pos in next_steps {
                pending.insert((count + 1, next_pos));
            }
        }

        unreachable!()
    }

    // Another map, this time containing the cost estimate for each pos in the original
    fn build_distance_table(&self) -> Vec<usize> {
        let mut distance_table = vec![usize::MAX; self.data.len()];
        let robot_start_positions = self.find_all_by_token('S');
        for start_pos in robot_start_positions {
            let mut visited = HashSet::new();
            visited.insert(start_pos);

            let mut pending = BTreeSet::new();
            pending.insert((0, start_pos));

            while let Some((distance, pos)) = pending.pop_first() {
                if distance_table[self.index_for(pos)] == usize::MAX {
                    distance_table[self.index_for(pos)] = distance;
                }

                for next_pos in self.valid_next_steps_for(pos) {
                    if visited.insert(next_pos) {
                        pending.insert((distance + 1, next_pos));
                    }
                }
            }
        }

        distance_table
    }

    fn estimate_cost_for_each_robot(
        &self,
        distance_table: &[usize],
        pos: &[(isize, isize)],
    ) -> usize {
        pos.iter()
            .map(|pos| {
                let idx = self.index_for(*pos);
                distance_table[idx]
            })
            .max()
            .unwrap()
    }

    fn solve_for_all_robots(&self) -> usize {
        let distance_table = self.build_distance_table();

        let start = self.find_robots();

        let mut visited = HashSet::new();

        let mut pending = BTreeSet::new();
        pending.insert((
            self.estimate_cost_for_each_robot(&distance_table, &start),
            0,
            start,
        ));

        while let Some((_, count, cur_pos)) = pending.pop_first() {
            if cur_pos.iter().all(|cur_pos| self.at(*cur_pos) == 'S') {
                return count;
            }

            visited.insert(cur_pos.clone());

            let next_steps = self
                .valid_next_steps_for_all_robots(&cur_pos)
                .into_iter()
                .filter(|p| !visited.contains(p))
                .collect_vec();

            for next_pos in next_steps {
                let estimated_cost =
                    count + self.estimate_cost_for_each_robot(&distance_table, &next_pos);
                pending.insert((estimated_cost, count + 1, next_pos));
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

fn part2(maps: &[Map]) -> usize {
    maps.iter().map(|map| map.solve_for_all_robots()).product()
}

fn main() {
    let maps = read_maps(std::io::stdin().lines().map(|l| l.unwrap()));
    let solution = part1(&maps);

    println!("solution 1: {solution}");

    let solution = part2(&maps);
    println!("solution 2: {solution}");
}
