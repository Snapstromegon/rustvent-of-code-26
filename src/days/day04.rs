use crate::solution::{Solution, SolvedValue};

fn barcode_at_every_nth_char(barcode: &[Color], n: usize, i: usize) -> Option<Color> {
    // println!("Checking every {}th character of {:?}", n, barcode);
    let mut result: Option<Color> = None;
    barcode
        .iter()
        .skip(i)
        .step_by(n)
        .try_for_each(|&color| {
            // println!("Checking color {:?} at program length {} offset {}", color, n, i);
            match (result, color) {
                (None, new) => result = Some(new),
                (Some(Color::Any), _) => result = Some(color),
                (Some(_), Color::Any) => {},
                (Some(existing), new) if existing == new => result = Some(existing),
                _ => return Err(()),
            }
            Ok(())
        })
        .ok()?;
    result
}

fn find_barcode_instructions(barcode: &[Color]) -> Vec<Color> {
    'programlength: for len in 1..barcode.len() {
        let mut program = vec![Color::Any; len];
        for i in 0..len {
            if let Some(res) = barcode_at_every_nth_char(barcode, len, i) {
                program[i] = res;
            } else {
                continue 'programlength;
            }
        }
        return program;
    }
    barcode.to_vec()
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
        let total_instructions: usize = input
            .lines()
            .map(|line| {
                line.chars()
                    .filter_map(|c| Color::try_from(c).ok())
                    .collect::<Vec<Color>>()
            })
            .map(|barcode| find_barcode_instructions(&barcode).len())
            .sum();

        Some(total_instructions.into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let barcode = input
            .replace('\n', "")
            .chars()
            .filter_map(|c| Color::try_from(c).ok())
            .collect::<Vec<Color>>();
        let program = find_barcode_instructions(&barcode);
        Some(program.len().into())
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
