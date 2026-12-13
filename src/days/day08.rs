use crate::solution::{Solution, SolvedValue};

fn character_at_pos(seed: &str, mut pos: usize) -> char {
    let n = seed.len();
    while pos >= n {
        let m = pos - n;
        let k = (8 * m + 1).isqrt().wrapping_sub(1) / 2; // usize::isqrt, Rust 1.84+
        pos = 2 * k - (m - k * (k + 1) / 2);
    }
    seed.chars().nth(pos).unwrap()
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let lines = input.lines().collect::<Vec<_>>();
        let seed = lines[0].split_once(": ").unwrap().1;
        let start: usize = lines[1].split_once(": ").unwrap().1.parse().unwrap();
        let length: usize = lines[2].split_once(": ").unwrap().1.parse().unwrap();
        Some(
            ((start - 1)..(start + length - 1))
                .map(|i| character_at_pos(seed, i))
                .collect::<String>()
                .into(),
        )
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let lines = input.lines().collect::<Vec<_>>();
        let seed = lines[0].split_once(": ").unwrap().1;
        let mut start: usize = lines[1].split_once(": ").unwrap().1.parse().unwrap();
        let length: usize = lines[2].split_once(": ").unwrap().1.parse().unwrap();
        start += 100_000_000_000_000;
        Some(
            ((start - 1)..(start + length - 1))
                .map(|i| character_at_pos(seed, i))
                .collect::<String>()
                .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 8;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some("dceacbed".into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some("fqphvmkbmfbhvmfq".into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some("edebcaac".into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some("mkbqphhbfmkbqpmv".into()));
    }
}
