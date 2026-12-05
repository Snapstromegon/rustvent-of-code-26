use std::{collections::HashSet, str::FromStr};

use crate::solution::{Solution, SolvedValue};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Devide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(self, input: usize) -> usize {
        match self {
            Self::Append(n) => input * 10 + n,
            Self::Multiply(n) => input * n,
            Self::Devide(n) => input / n,
            Self::Backspace => input / 10,
            Self::Octal => format!("{input:o}").parse().unwrap(),
            Self::Replace(a, b) => format!("{input}")
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let content = &s[1..(s.len() - 1)];
        match content.chars().next().unwrap() {
            '*' => Ok(Button::Multiply(content[1..].parse().unwrap())),
            '/' => Ok(Button::Devide(content[1..].parse().unwrap())),
            'o' => Ok(Button::Octal),
            'b' => Ok(Button::Backspace),
            _ => {
                if let Some((a, b)) = content.split_once("->") {
                    Ok(Button::Replace(a.parse().unwrap(), b.parse().unwrap()))
                } else {
                    Ok(Button::Append(content.parse().unwrap()))
                }
            }
        }
    }
}

fn get_reachables_by_itartions(
    buttons: &[Button],
    start: usize,
    iterations: usize,
) -> HashSet<usize> {
    buttons.iter().fold(HashSet::new(), |mut res, button| {
        let next_start = button.apply(start);
        res.insert(next_start);
        if iterations > 1 {
            res.extend(&get_reachables_by_itartions(
                buttons,
                next_start,
                iterations - 1,
            ));
        }
        res
    })
}

fn get_reachables_under_10k(buttons: &[Button], start: usize, res: &mut HashSet<usize>) {
    for button in buttons {
        let next_start = button.apply(start);
        if !res.contains(&next_start) && next_start < 10_000 {
            res.insert(next_start);
            get_reachables_under_10k(buttons, next_start, res);
        }
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let buttons: Vec<Button> = input
            .split_whitespace()
            .filter_map(|b| Button::from_str(b).ok())
            .collect();
        let reachables = get_reachables_by_itartions(&buttons, 0, 3);
        Some(reachables.iter().sum::<usize>().into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let buttons: Vec<Button> = input
            .split_whitespace()
            .filter_map(|b| Button::from_str(b).ok())
            .collect();
        let mut reachables = HashSet::new();
        get_reachables_under_10k(&buttons, 0, &mut reachables);
        Some(reachables.iter().sum::<usize>().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 5;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(4_268.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(21_505.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(35_332_647.into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(39_105_514.into()));
    }
}
