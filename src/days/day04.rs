use crate::solution::{Solution, SolvedValue};

fn barcode_at_every_nth_char(barcode: &[Color], n: usize, i: usize) -> Option<Color> {
    barcode
        .iter()
        .skip(i)
        .step_by(n)
        .try_fold(Color::Any, |acc, &color| match (acc, color) {
            (Color::Any, new) => Ok(new),
            (existing, Color::Any) => Ok(existing),
            (existing, new) if existing == new => Ok(existing),
            _ => Err(()),
        })
        .ok()
}

fn find_barcode_instructions(barcode: &[Color]) -> Vec<Color> {
    barcode
        .iter()
        .enumerate()
        .find_map(|(len, _)| {
            (0..=len)
                .map(|i| barcode_at_every_nth_char(barcode, len + 1, i))
                .collect()
        })
        .unwrap_or_else(|| barcode.to_vec())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            '?' => Ok(Color::Any),
            _ => Err(()),
        }
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        Some(
            input
                .lines()
                .map(|line| {
                    line.chars()
                        .filter_map(|c| Color::try_from(c).ok())
                        .collect::<Vec<Color>>()
                })
                .map(|barcode| find_barcode_instructions(&barcode).len())
                .sum::<usize>()
                .into(),
        )
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        Some(
            find_barcode_instructions(
                &input
                    .replace('\n', "")
                    .chars()
                    .filter_map(|c| Color::try_from(c).ok())
                    .collect::<Vec<_>>(),
            )
            .len()
            .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 4;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(16.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(8_078.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(16.into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(1_857.into()));
    }
}
