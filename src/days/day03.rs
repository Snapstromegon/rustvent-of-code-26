use crate::solution::{Solution, SolvedValue};

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let map: Vec<Vec<bool>> = input
            .lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect();

        let trees: Vec<Vec<usize>> = map
            .iter()
            .map(|line| {
                line.iter()
                    .enumerate()
                    .filter_map(move |(col, is_tree)| is_tree.then_some(col))
                    .collect()
            })
            .collect();

        let mut squares = 0;

        for (row, line) in trees.iter().enumerate() {
            for (index, &col) in line.iter().enumerate() {
                for cmp_col in &line[index + 1..] {
                    let size = cmp_col - col;
                    if row + size < map.len() && map[row + size][col] && map[row + size][*cmp_col] {
                        squares += 1;
                    }
                }
            }
        }

        Some(squares.into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let mut trees = Vec::new();
        let mut trees_by_row = Vec::new();
        let map: Vec<Vec<bool>> = input
            .lines()
            .enumerate()
            .map(|(row, line)| {
                trees_by_row.push(0);
                line.chars()
                    .enumerate()
                    .map(|(col, c)| {
                        if c == '#' {
                            trees.push((row, col));
                            trees_by_row[row] = trees.len();
                            true
                        } else {
                            false
                        }
                    })
                    .collect()
            })
            .collect();

        let mut squares = 0;

        for (index, corner1) in trees.iter().enumerate() {
            for corner2 in &trees[index + 1
                ..(trees_by_row[(corner1.0 + corner1.1).min(trees_by_row.len() - 1)]
                    .min(trees.len()))]
            {
                let diff = (
                    corner2.0.wrapping_sub(corner1.0),
                    corner2.1.wrapping_sub(corner1.1),
                );

                let corner3 = (
                    corner2.0.wrapping_add(diff.1),
                    corner2.1.wrapping_sub(diff.0),
                );
                let corner4 = (
                    corner1.0.wrapping_add(diff.1),
                    corner1.1.wrapping_sub(diff.0),
                );
                if corner2.1 <= corner1.1 || corner3.0 >= map.len() {
                    continue;
                }

                squares +=
                    usize::from(map[corner3.0][corner3.1]) * usize::from(map[corner4.0][corner4.1]);
            }
        }
        Some(squares.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 3;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(30.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(318.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(196.into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(1_284.into()));
    }
}
