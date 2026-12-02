use std::str::FromStr;

use crate::solution::{Solution, SolvedValue};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Waypoint {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Waypoint::Red),
            "o" => Ok(Waypoint::Orange),
            "y" => Ok(Waypoint::Yellow),
            "g" => Ok(Waypoint::Green),
            "b" => Ok(Waypoint::Blue),
            "v" => Ok(Waypoint::Violet),
            _ => Err(()),
        }
    }
}

impl Waypoint {
    fn loop_index(&self) -> isize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
    fn looping_distance_to(&self, other: &Waypoint) -> usize {
        let distance = other.loop_index() - self.loop_index();
        (match distance {
            0 => 6,
            x if x < 0 => 6 + x,
            x => x,
        }) as usize
    }
    fn from_index(index: usize) -> Option<Waypoint> {
        match index {
            0 => Some(Waypoint::Red),
            1 => Some(Waypoint::Orange),
            2 => Some(Waypoint::Yellow),
            3 => Some(Waypoint::Green),
            4 => Some(Waypoint::Blue),
            5 => Some(Waypoint::Violet),
            _ => None,
        }
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let mut total_distance = 0;
        let mut last_waypoint = Waypoint::Red;
        for c in input.chars() {
            if let Ok(target_waypoint) = Waypoint::from_str(&c.to_string()) {
                total_distance += last_waypoint.looping_distance_to(&target_waypoint);
                last_waypoint = target_waypoint;
            } else {
                println!("Invalid waypoint: {}", c);
            }
        }
        Some(total_distance.into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let mut colors = input
            .chars()
            .filter_map(|c| Waypoint::from_str(&c.to_string()).ok())
            .fold([0; 6], |mut acc, waypoint| {
                acc[waypoint.loop_index() as usize] += 1;
                acc
            });

        let mut steps: isize = 0;
        let mut current_waypoint = Waypoint::Red;
        for target in [Waypoint::Red, Waypoint::Violet, Waypoint::Blue, Waypoint::Green, Waypoint::Yellow, Waypoint::Orange] {
            let i = target.loop_index() as usize;
            if colors[i] > 0 {
                steps += current_waypoint.looping_distance_to(&target) as isize;
                steps += (colors[i] - 1) * 6;
                current_waypoint = target;
            }
        }

        Some((steps as usize).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 2;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(30.into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some(3_681.into()));
    }

    #[test]
    fn test_part2_example() {
        let input = read_input(DAY, true, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(103.into()));
    }
    #[test]
    fn test_part2_challenge() {
        let input = read_input(DAY, false, 2).unwrap();
        assert_eq!(Day.part2(&input), Some(5_935.into()));
    }
}
