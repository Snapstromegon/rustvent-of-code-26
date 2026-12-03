use crate::solution::{Solution, SolvedValue};

fn is_tree_in_map(map: &[Vec<bool>], pos: (usize, usize)) -> bool {
    map.get(pos.0)
        .and_then(|line| line.get(pos.1))
        .copied()
        .unwrap_or(false)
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
                    if is_tree_in_map(&map, (row + size, col))
                        && is_tree_in_map(&map, (row + size, *cmp_col))
                    {
                        squares += 1;
                    }
                }
            }
        }

        Some(squares.into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let mut map: Vec<Vec<bool>> = input
            .lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect();

        let trees: Vec<(isize, isize)> = map
            .iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.iter().enumerate().filter_map(move |(col, is_tree)| {
                    is_tree.then_some((row.cast_signed(), col.cast_signed()))
                })
            })
            .collect();

        let mut squares = 0;

        for (index, corner1) in trees.iter().enumerate() {

            for corner2 in &trees[index + 1..] {
                let (compare_row, compare_col) = *corner2;
                let diff = (compare_row - corner1.0, compare_col - corner1.1);

                let corner3 = (compare_row + diff.1, compare_col - diff.0);
                let corner4 = (corner1.0 + diff.1, corner1.1 - diff.0);

                if is_tree_in_map(&map, (corner3.0.cast_unsigned(), corner3.1.cast_unsigned()))
                    && is_tree_in_map(&map, (corner4.0.cast_unsigned(), corner4.1.cast_unsigned()))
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
