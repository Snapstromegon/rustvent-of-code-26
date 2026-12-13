use std::{
    collections::VecDeque,
    fmt::{Display, Write},
    str::FromStr,
};

use crate::solution::{Solution, SolvedValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cable {
    Obstruction,
    Damaged,
    Vertical,
    Horiziontal,
    TopToRight,
    TopToLeft,
    BottomToRight,
    BottomToLeft,
}

impl Cable {
    fn print_time(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horiziontal => 3,
            Self::BottomToRight => 5,
            Self::BottomToLeft => 7,
            Self::TopToRight => 11,
            Self::TopToLeft => 13,
            _ => 0,
        }
    }

    /// Conencts to order [top, right, bottom, left]
    fn connects_to(self) -> [bool; 4] {
        match self {
            Self::Vertical => [true, false, true, false],
            Self::Horiziontal => [false, true, false, true],
            Self::BottomToLeft => [false, false, true, true],
            Self::BottomToRight => [false, true, true, false],
            Self::TopToLeft => [true, false, false, true],
            Self::TopToRight => [true, true, false, false],
            Self::Damaged => [true, true, true, true],
            Self::Obstruction => [false, false, false, false],
        }
    }
}

impl From<char> for Cable {
    fn from(s: char) -> Self {
        match s {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horiziontal,
            'L' => Self::TopToRight,
            'F' => Self::BottomToRight,
            'J' => Self::TopToLeft,
            '7' => Self::BottomToLeft,
            _ => unreachable!("Invalid cell"),
        }
    }
}

impl Display for Cable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Self::Damaged => '.',
            Self::Obstruction => '#',
            Self::BottomToLeft => '7',
            Self::BottomToRight => 'F',
            Self::TopToLeft => 'J',
            Self::TopToRight => 'L',
            Self::Horiziontal => '-',
            Self::Vertical => '|',
        })
    }
}

#[derive(Debug, Clone)]
struct Mainboard(Vec<Vec<Cable>>);

impl Mainboard {
    fn print_time(&self) -> usize {
        self.0
            .iter()
            .enumerate()
            .map(|(row, cols)| {
                cols.iter()
                    .enumerate()
                    .map(|(col, cable)| cable.print_time() * (1 + row + col * 1000))
                    .sum::<usize>()
            })
            .sum()
    }

    fn cable_at(&self, row: isize, col: isize) -> Cable {
        if row < 0
            || col < 0
            || row >= self.0.len().cast_signed()
            || col >= self.0[0].len().cast_signed()
        {
            Cable::Obstruction
        } else {
            self.0[row.cast_unsigned()][col.cast_unsigned()]
        }
    }

    fn deduce_position(&self, cable: Cable, (row, col): (usize, usize)) -> Option<Cable> {
        if cable != Cable::Damaged {
            return None;
        }
        let (row, col) = (row.cast_signed(), col.cast_signed());

        let dotted = [
            self.cable_at(row + 1, col),
            self.cable_at(row, col + 1),
            self.cable_at(row - 1, col),
            self.cable_at(row, col - 1),
        ];

        let non_dotted = [
            if dotted[0] == Cable::Damaged {
                Cable::Obstruction
            } else {
                dotted[0]
            },
            if dotted[1] == Cable::Damaged {
                Cable::Obstruction
            } else {
                dotted[1]
            },
            if dotted[2] == Cable::Damaged {
                Cable::Obstruction
            } else {
                dotted[2]
            },
            if dotted[3] == Cable::Damaged {
                Cable::Obstruction
            } else {
                dotted[3]
            },
        ];

        let mut res = match [
            non_dotted[2].connects_to()[2],
            non_dotted[1].connects_to()[3],
            non_dotted[0].connects_to()[0],
            non_dotted[3].connects_to()[1],
        ] {
            [true, true, false, false] => Some(Cable::TopToRight),
            [true, false, true, false] => Some(Cable::Vertical),
            [true, false, false, true] => Some(Cable::TopToLeft),
            [false, true, true, false] => Some(Cable::BottomToRight),
            [false, true, false, true] => Some(Cable::Horiziontal),
            [false, false, true, true] => Some(Cable::BottomToLeft),
            _ => None,
        };
        if res.is_none() {
            res = match [
                dotted[2].connects_to()[2],
                dotted[1].connects_to()[3],
                dotted[0].connects_to()[0],
                dotted[3].connects_to()[1],
            ] {
                [true, true, false, false] => Some(Cable::TopToRight),
                [true, false, true, false] => Some(Cable::Vertical),
                [true, false, false, true] => Some(Cable::TopToLeft),
                [false, true, true, false] => Some(Cable::BottomToRight),
                [false, true, false, true] => Some(Cable::Horiziontal),
                [false, false, true, true] => Some(Cable::BottomToLeft),
                _ => None,
            };
        }
        res
    }

    fn fill_board(&mut self) {
        let mut todo = VecDeque::from_iter(
            self.0
                .iter()
                .enumerate()
                .flat_map(|(row, cols)| cols.iter().enumerate().map(move |(col, _)| (row, col))),
        );

        while let Some((row, col)) = todo.pop_front() {
            let deduced = self.deduce_position(self.0[row][col], (row, col));
            if let Some(cable) = deduced {
                self.0[row][col] = cable;
                if row < self.0.len() - 1 {
                    todo.push_back((row + 1, col));
                }
                if row > 0 {
                    todo.push_back((row - 1, col));
                }
                if col < self.0[0].len() - 1 {
                    todo.push_back((row, col + 1));
                }
                if col > 0 {
                    todo.push_back((row, col - 1));
                }
            }
        }
    }
}

impl FromStr for Mainboard {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.lines()
                .map(|line| line.chars().map(Cable::from).collect())
                .collect(),
        ))
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.0 {
            for col in row {
                write!(f, "{col}")?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let mut board: Mainboard = input.parse().unwrap();
        // println!("{board}");
        board.fill_board();
        // println!("{board}");
        Some(board.print_time().into())
    }

    fn part2(&self, _input: &str) -> Option<SolvedValue> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 9;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(1_853_455.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(7_987_168_531.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), None);
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), None);
    }
}
