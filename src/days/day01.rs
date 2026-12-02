use rustc_hash::FxHashMap;

use crate::solution::{Solution, SolvedValue};

fn lines_to_sorted_key_counts(input: &str) -> Vec<(usize, usize)> {
    let mut lines: Vec<(usize, usize)> = input
        .lines()
        .filter_map(|line| line.parse::<usize>().ok())
        .fold(FxHashMap::default(), |mut acc, x| {
            *acc.entry(x).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();
    lines.sort_unstable_by_key(|(_, count)| *count);
    lines
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        Some(
            lines_to_sorted_key_counts(input)
                .iter()
                .rev()
                .take(3)
                .fold(1, |acc, cur| acc * cur.0)
                .into(),
        )
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        Some(
            lines_to_sorted_key_counts(input)
                .iter()
                .take(3)
                .fold(1, |acc, cur| acc * cur.0)
                .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 1;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(186_276.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(112_105_312.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(193_050.into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(142_554_384.into()));
    }
}
