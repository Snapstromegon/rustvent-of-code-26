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
        let mut lines = input.lines();
        let w = lines.next()?.len();
        let h = lines.count() + 1;
        let mut grid = vec![false; h * w];
        let mut trees: Vec<(usize, usize)> = Vec::new();
        // idx[y*(w+1)+x] = index of first tree at or after (x, y) in reading order
        let mut idx = vec![0usize; h * (w + 1)];
        for (y, line) in input.lines().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                idx[y * (w + 1) + x] = trees.len();
                if c == b'#' {
                    grid[y * w + x] = true;
                    trees.push((x, y));
                }
            }
            idx[y * (w + 1) + w] = trees.len();
        }
        let mut squares = 0;
        for &(x1, y1) in &trees {
            for y2 in y1..(y1 + 1 + x1).min(h) {
                let from = idx[y2 * (w + 1) + x1 + 1];
                let to = idx[y2 * (w + 1) + (x1 + h - y2).min(w)];
                for &(x2, _) in &trees[from..to] {
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    squares += usize::from(grid[(y2 + dx) * w + x2 - dy])
                        & usize::from(grid[(y1 + dx) * w + x1 - dy]);
                }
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
