use std::collections::VecDeque;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::solution::{Solution, SolvedValue};

type LightGrid = FxHashMap<usize, FxHashSet<usize>>;

fn build_lightgrid(input: &str) -> LightGrid {
    input.lines().fold(FxHashMap::default(), |mut grid, line| {
        let (from, tos) = line.split_once('-').unwrap();
        let from = from.parse().unwrap();
        for to in tos.split(',') {
            let to = to.parse().unwrap();
            grid.entry(from).or_insert(FxHashSet::default()).insert(to);
            grid.entry(to).or_insert(FxHashSet::default()).insert(from);
        }
        grid
    })
}

fn build_lightcoordinates(grid: &LightGrid) -> Vec<Vec<usize>> {
    let first_corner = *grid.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let grid_size = grid.len().isqrt();
    let mut res = vec![vec![0; grid_size]; grid_size];
    let mut coordinates = FxHashMap::default();
    let mut todo = VecDeque::from(vec![first_corner]);

    while let Some(next) = todo.pop_front() {
        let (visited, unvisited): (Vec<usize>, Vec<usize>) = grid
            .get(&next)
            .unwrap()
            .iter()
            .partition(|&neighbour| coordinates.contains_key(neighbour));

        let pos = match visited[..] {
            [] => (0, 0),
            [x] => match coordinates.get(&x).unwrap() {
                (0, 0) if res[0][1] == 0 => (0, 1),
                (0, 0) => (1, 0),
                (0, x) => (0, x + 1),
                (x, 0) => (x + 1, 0),
                _ => unreachable!("Should only exist for top left row/col"),
            },
            [a, b, ..] => {
                let existing_a = coordinates.get(&a).unwrap();
                let existing_b = coordinates.get(&b).unwrap();
                (
                    existing_a.0.max(existing_b.0),
                    existing_a.1.max(existing_b.1),
                )
            }
        };
        coordinates.insert(next, pos);
        res[pos.0][pos.1] = next;
        todo.extend(
            unvisited
                .iter()
                .filter(|entry| !todo.contains(entry))
                .copied()
                .collect::<Vec<_>>(),
        );
    }

    res
}

fn find_position_of(grid: &[Vec<usize>], target: usize) -> (usize, usize) {
    grid.iter()
        .enumerate()
        .find_map(|(row, items)| {
            items
                .iter()
                .enumerate()
                .find_map(|(col, &item)| (item == target).then_some((row, col)))
        })
        .unwrap()
}

fn position_delta(a: (usize, usize), b: (usize, usize)) -> (isize, isize) {
    (
        b.0.cast_signed() - a.0.cast_signed(),
        b.1.cast_signed() - a.1.cast_signed(),
    )
}

fn target_light_position(grid: &[Vec<usize>]) -> (usize, usize) {
    let mut grid = grid.to_vec();

    let targets = if grid.len() == 3 {
        // example
        [(11, 20), (10, 22), (12, 20)]
    } else {
        [(47, 30), (29, 59), (56, 35)]
    };

    let positions = [
        find_position_of(&grid, 1),
        find_position_of(&grid, 2),
        find_position_of(&grid, 3),
    ];

    let target_delta = position_delta(targets[0], targets[1]);
    let positions_delta = position_delta(positions[0], positions[1]);

    if positions_delta.0 == -target_delta.0 || positions_delta.0 == target_delta.1 {
        grid = flip_vertical(&grid);
    }
    if positions_delta.1 == -target_delta.1 || positions_delta.1 == -target_delta.0 {
        grid = flip_horizontal(&grid);
    }
    if positions_delta.1 == target_delta.0 || positions_delta.1 == -target_delta.0 {
        grid = rotate_90_clockwise(&grid);
    }

    let pos_1 = find_position_of(&grid, 1);
    let offset = (targets[0].0 - pos_1.0, targets[0].1 - pos_1.1);

    if grid.len() == 3 {
        // example
        let pos_7 = find_position_of(&grid, 7);
        (pos_7.0 + offset.0, pos_7.1 + offset.1)
    } else {
        let pos_2026 = find_position_of(&grid, 2026);
        (pos_2026.0 + offset.0, pos_2026.1 + offset.1)
    }
}

fn rotate_90_clockwise(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    (0..grid.len())
        .map(|col| (0..grid.len()).rev().map(|row| grid[row][col]).collect())
        .collect()
}

fn flip_horizontal(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    (0..grid.len())
        .map(|row| {
            (0..grid.len())
                .map(|col| grid[row][grid.len() - 1 - col])
                .collect()
        })
        .collect()
}

fn flip_vertical(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    (0..grid.len())
        .map(|row| {
            (0..grid.len())
                .map(|col| grid[grid.len() - 1 - row][col])
                .collect()
        })
        .collect()
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let grid = build_lightgrid(input);
        let coordinated = build_lightcoordinates(&grid);
        Some(coordinated[coordinated.len() / 2][coordinated.len() / 2].into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let grid = build_lightgrid(input);
        let coordinated = build_lightcoordinates(&grid);
        let target_pos = target_light_position(&coordinated);
        Some(format!("{},{}", target_pos.0, target_pos.1).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 6;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(6.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(849.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some("12,22".into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some("35,39".into()));
    }
}
