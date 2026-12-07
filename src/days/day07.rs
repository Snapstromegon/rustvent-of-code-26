use rustc_hash::{FxHashMap, FxHashSet};

use crate::solution::{Solution, SolvedValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum LocationReference<'a> {
    Absolute(isize, isize),
    Relative(isize, isize, &'a str),
    Between(&'a str, &'a str),
    Extend(&'a str, &'a str),
}

impl<'a> From<&'a str> for LocationReference<'a> {
    fn from(s: &'a str) -> Self {
        if s.starts_with("at ") {
            let parts = s[3..].split_once(',').unwrap();
            return LocationReference::Absolute(parts.0.parse().unwrap(), parts.1.parse().unwrap());
        }
        if s.starts_with("between ") {
            let (from, to) = s[8..].split_once(" and ").unwrap();
            return LocationReference::Between(from, to);
        }
        let (pos, reference) = s.split_once(" from ").unwrap();
        let parts = pos.split_once(',').unwrap();
        let pos = (parts.0.parse().unwrap(), parts.1.parse().unwrap());
        return LocationReference::Relative(pos.0, pos.1, reference);
    }
}

#[derive(Debug)]
struct Map<'a>(FxHashMap<&'a str, Vec<LocationReference<'a>>>);

impl<'a> Map<'a> {
    fn resolve(
        &self,
        target: &'a str,
        already_used: &mut FxHashSet<(&'a str, LocationReference<'a>)>,
        memo: &mut FxHashMap<&'a str, (isize, isize)>,
    ) -> Option<(isize, isize)> {
        if let Some(&res) = memo.get(&target) {
            return Some(res);
        }
        let locations = self.0.get(&target).unwrap();
        let candidates = locations
            .iter()
            .filter(|&loc| !already_used.contains(&(target, *loc)))
            .collect::<Vec<_>>();
        println!("Resolving location {target}: {locations:?} - {candidates:?}");
        let res = candidates.iter().find_map(|location| {
            already_used.insert((target, **location));
            let mut already_used_clone = already_used.clone();
            let res = match location {
                LocationReference::Absolute(x, y) => Some((*x, *y)),
                LocationReference::Relative(x, y, reference) => self
                    .resolve(*reference, &mut already_used_clone, memo)
                    .map(|(ref_x, ref_y)| (ref_x + x, ref_y + y)),
                LocationReference::Between(a, b) => {
                    let (a_x, a_y) = self.resolve(a, &mut already_used_clone, memo)?;
                    let (b_x, b_y) = self.resolve(b, &mut already_used_clone, memo)?;
                    Some(((a_x + b_x) / 2, (a_y + b_y) / 2))
                }
                LocationReference::Extend(a, b) => {
                    let (a_x, a_y) = self.resolve(a, &mut already_used_clone, memo)?;
                    let (b_x, b_y) = self.resolve(b, &mut already_used_clone, memo)?;
                    let (d_x, d_y) = (b_x - a_x, b_y - a_y);
                    Some((b_x + d_x, b_y + d_y))
                }
            }?;
            already_used.extend(already_used_clone);
            Some(res)
        })?;
        memo.insert(target, res);
        println!("Resolved {target} to {res:?}");
        Some(res)
    }

    fn print(&self) {
        println!("Printing Map:");
        for (key, locators) in &self.0 {
            println!("{key} =>");
            for locator in locators {
                println!("\t{locator:?}");
            }
        }
    }
}

impl<'a> From<&'a str> for Map<'a> {
    fn from(input: &'a str) -> Self {
        Self(
            input
                .lines()
                .flat_map(|s| {
                    let (reference, location) = s.split_once(" is ").unwrap();
                    let location = LocationReference::from(location);
                    match location {
                        LocationReference::Absolute(..) => vec![(reference, location)],
                        LocationReference::Relative(x, y, target) => vec![
                            (reference, location),
                            (target, LocationReference::Relative(-x, -y, reference)),
                        ],
                        LocationReference::Between(a, b) => vec![
                            (reference, location),
                            (a, LocationReference::Extend(b, reference)),
                            (b, LocationReference::Extend(a, reference)),
                        ],
                        LocationReference::Extend(..) => unreachable!("Extend is never in input"),
                    }
                })
                .fold(FxHashMap::default(), |mut map, (reference, location)| {
                    map.entry(&reference).or_insert(vec![]).push(location);
                    map
                }),
        )
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let map = Map::from(input);
        let (shovel_x, shovel_y) = map.resolve(
            "SHOVEL",
            &mut FxHashSet::default(),
            &mut FxHashMap::default(),
        )?;
        Some(format!("{shovel_x},{shovel_y}").into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let map = Map::from(input);
        if !map.0.contains_key("X") {
            return None;
        }
        // map.print();
        let mut already_used = FxHashSet::default();
        if let Some((shovel_x, shovel_y)) =
            map.resolve("X", &mut already_used, &mut FxHashMap::default())
        {
            return Some(format!("{shovel_x},{shovel_y}").into());
        }
        println!("Already Used: {already_used:?}");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Solution;
    use crate::utils::read_input;

    const DAY: usize = 7;

    #[test]
    fn test_part1_example() {
        let input = read_input(DAY, true, 1).unwrap();
        assert_eq!(Day.part1(&input), Some("10185,13797".into()));
    }
    #[test]
    fn test_part1_challenge() {
        let input = read_input(DAY, false, 1).unwrap();
        assert_eq!(Day.part1(&input), Some("13456,19556".into()));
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
