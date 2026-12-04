use crate::solution::{Solution, SolvedValue};

fn is_tree_in_map(map: &[Vec<bool>], pos: (isize, isize)) -> bool {
    if pos.0 < 0
        || pos.1 < 0
        || pos.0 >= map.len().cast_signed()
        || pos.1 >= map[0].len().cast_signed()
    {
        return false;
    }
    map[pos.0.cast_unsigned()][pos.1.cast_unsigned()]
}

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
        let mut map: Vec<Vec<bool>> = input
            .lines()
            .enumerate()
            .map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(|(col, c)| {
                        if c == '#' {
                            trees.push((row.cast_signed(), col.cast_signed()));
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
            for corner2 in &trees[index + 1..] {
                if corner2.1 < corner1.1 {
                    continue;
                }
                let diff = (corner2.0 - corner1.0, corner2.1 - corner1.1);

                let corner3 = (corner2.0 + diff.1, corner2.1 - diff.0);
                let corner4 = (corner1.0 + diff.1, corner1.1 - diff.0);

                if is_tree_in_map(&map, corner3)
                    && is_tree_in_map(&map, corner4)
                {
                    squares += 1;
                }
            }
            map[corner1.0.cast_unsigned()][corner1.1.cast_unsigned()] = false;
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
