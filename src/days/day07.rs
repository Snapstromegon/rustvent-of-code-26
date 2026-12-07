use rustc_hash::FxHashMap;

use crate::solution::{Solution, SolvedValue};

type Pos = (isize, isize);

/// One input line as `sum(coef * point) = constant`, for x and y at once.
/// `P is at c`: P = c; `P is d from R`: P - R = d; `P is between A and B`: 2P - A - B = 0.
struct Equation {
    /// (point id, coefficient)
    terms: Vec<(usize, isize)>,
    constant: Pos,
}

fn parse_pos(text: &str) -> Pos {
    let (x, y) = text.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn gcd(a: isize, b: isize) -> isize {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Weighted union-find: returns (root, position(point) - position(root)).
fn find_root(parent: &mut [usize], offset: &mut [Pos], point: usize) -> (usize, Pos) {
    let direct_parent = parent[point];
    if direct_parent == point {
        return (point, (0, 0));
    }
    let (root, parent_offset) = find_root(parent, offset, direct_parent);
    offset[point] = (
        offset[point].0 + parent_offset.0,
        offset[point].1 + parent_offset.1,
    );
    parent[point] = root;
    (root, offset[point])
}

/// Integer Gauss-Jordan on `column_count` coefficient columns (extra columns ride along);
/// rows are divided by their gcd to keep numbers small.
/// Returns the pivot row of each column and the number of pivots.
fn gauss_jordan(matrix: &mut [Vec<isize>], column_count: usize) -> (Vec<Option<usize>>, usize) {
    let mut pivot_row_of_column = vec![None; column_count];
    let mut next_pivot_row = 0;
    for column in 0..column_count {
        let Some(found_row) = (next_pivot_row..matrix.len()).find(|&row| matrix[row][column] != 0)
        else {
            continue;
        };
        matrix.swap(next_pivot_row, found_row);
        let pivot = matrix[next_pivot_row].clone();
        for (row_idx, row) in matrix.iter_mut().enumerate() {
            if row_idx == next_pivot_row || row[column] == 0 {
                continue;
            }
            let common = gcd(pivot[column], row[column]);
            let (pivot_factor, row_factor) = (pivot[column] / common, row[column] / common);
            for (cell, &pivot_cell) in row.iter_mut().zip(&pivot) {
                *cell = *cell * pivot_factor - pivot_cell * row_factor;
            }
            let row_gcd = row.iter().fold(0, |acc, &cell| gcd(acc, cell));
            if row_gcd > 1 {
                for cell in &mut *row {
                    *cell /= row_gcd;
                }
            }
        }
        pivot_row_of_column[column] = Some(next_pivot_row);
        next_pivot_row += 1;
    }
    (pivot_row_of_column, next_pivot_row)
}

struct Map<'a> {
    point_ids: FxHashMap<&'a str, usize>,
    equations: Vec<Equation>,
}

impl<'a> From<&'a str> for Map<'a> {
    fn from(input: &'a str) -> Self {
        let mut point_ids = FxHashMap::default();
        let mut intern = |name: &'a str| {
            let next_id = point_ids.len();
            *point_ids.entry(name).or_insert(next_id)
        };
        let mut equations = vec![];
        for line in input.lines() {
            let (name, location) = line.split_once(" is ").unwrap();
            let point = intern(name);
            equations.push(if let Some(coords) = location.strip_prefix("at ") {
                Equation {
                    terms: vec![(point, 1)],
                    constant: parse_pos(coords),
                }
            } else if let Some(endpoints) = location.strip_prefix("between ") {
                let (first, second) = endpoints.split_once(" and ").unwrap();
                Equation {
                    terms: vec![(point, 2), (intern(first), -1), (intern(second), -1)],
                    constant: (0, 0),
                }
            } else {
                let (delta, reference) = location.split_once(" from ").unwrap();
                Equation {
                    terms: vec![(point, 1), (intern(reference), -1)],
                    constant: parse_pos(delta),
                }
            });
        }
        Self {
            point_ids,
            equations,
        }
    }
}

impl Map<'_> {
    /// Stage 1: any equation with exactly one unknown determines it. Linear time via a work queue.
    /// `None` on contradiction.
    fn propagate(&self) -> Option<Vec<Option<Pos>>> {
        let mut positions: Vec<Option<Pos>> = vec![None; self.point_ids.len()];
        let mut equations_of_point = vec![vec![]; positions.len()];
        for (eq_idx, equation) in self.equations.iter().enumerate() {
            for &(point, _) in &equation.terms {
                equations_of_point[point].push(eq_idx);
            }
        }
        let mut pending: Vec<usize> = (0..self.equations.len()).collect();
        while let Some(eq_idx) = pending.pop() {
            let (unknown_terms, constant) = Self::substitute(&self.equations[eq_idx], &positions);
            let is_midpoint = self.equations[eq_idx].terms.len() == 3;
            match unknown_terms[..] {
                // Real inputs contain midpoints rounded by 1, so tolerate that for `between` lines.
                [] if constant.0.abs().max(constant.1.abs()) > isize::from(is_midpoint) => {
                    return None;
                }
                // shortcut: assumes the division is exact (whole-number midpoints).
                [(point, coef)] => {
                    positions[point] = Some((constant.0 / coef, constant.1 / coef));
                    pending.extend(&equations_of_point[point]);
                }
                _ => {}
            }
        }
        Some(positions)
    }

    /// Moves known points to the constant side; returns the remaining unknown terms and the constant.
    fn substitute(equation: &Equation, positions: &[Option<Pos>]) -> (Vec<(usize, isize)>, Pos) {
        let mut constant = equation.constant;
        let mut unknown_terms = vec![];
        for &(point, coef) in &equation.terms {
            match positions[point] {
                Some((x, y)) => constant = (constant.0 - coef * x, constant.1 - coef * y),
                None => unknown_terms.push((point, coef)),
            }
        }
        (unknown_terms, constant)
    }

    fn solve(&self, target: &str) -> Option<Pos> {
        let target_point = *self.point_ids.get(target)?;
        let positions = self.propagate()?;
        if positions[target_point].is_some() {
            return positions[target_point];
        }

        // Stage 2a: `P - R = d` between two unknowns -> union-find with offsets.
        let point_count = positions.len();
        let mut parent: Vec<usize> = (0..point_count).collect();
        let mut offset: Vec<Pos> = vec![(0, 0); point_count];
        let mut midpoint_equations = vec![];
        for equation in &self.equations {
            let (terms, constant) = Self::substitute(equation, &positions);
            match terms[..] {
                [(point, 1), (reference, -1)] | [(reference, -1), (point, 1)] => {
                    let (point_root, point_offset) = find_root(&mut parent, &mut offset, point);
                    let (ref_root, ref_offset) = find_root(&mut parent, &mut offset, reference);
                    let root_difference = (
                        constant.0 + ref_offset.0 - point_offset.0,
                        constant.1 + ref_offset.1 - point_offset.1,
                    );
                    if point_root == ref_root {
                        if root_difference != (0, 0) {
                            return None;
                        }
                    } else {
                        parent[point_root] = ref_root;
                        offset[point_root] = root_difference;
                    }
                }
                _ => midpoint_equations.push((terms, constant)),
            }
        }

        // Stage 2b: remaining equations (the midpoints) over component roots, one column per root.
        let mut column_of_root: FxHashMap<usize, usize> = FxHashMap::default();
        let mut sparse_rows = vec![];
        for (terms, mut constant) in midpoint_equations {
            let mut coefficients: FxHashMap<usize, isize> = FxHashMap::default();
            for (point, coef) in terms {
                let (root, root_offset) = find_root(&mut parent, &mut offset, point);
                constant = (
                    constant.0 - coef * root_offset.0,
                    constant.1 - coef * root_offset.1,
                );
                *coefficients.entry(root).or_default() += coef;
            }
            coefficients.retain(|_, coef| *coef != 0);
            if coefficients.is_empty() {
                // only midpoints are left here, which may be rounded by 1
                if constant.0.abs().max(constant.1.abs()) > 1 {
                    return None;
                }
                continue;
            }
            for &root in coefficients.keys() {
                let next_column = column_of_root.len();
                column_of_root.entry(root).or_insert(next_column);
            }
            sparse_rows.push((coefficients, constant));
        }
        let column_count = column_of_root.len();
        // Each row: `column_count` coefficients, then the x and y constants.
        let mut matrix: Vec<Vec<isize>> = sparse_rows
            .iter()
            .map(|(coefficients, constant)| {
                let mut row = vec![0; column_count + 2];
                for (root, &coef) in coefficients {
                    row[column_of_root[root]] = coef;
                }
                (row[column_count], row[column_count + 1]) = *constant;
                row
            })
            .collect();

        let (pivot_row_of_column, next_pivot_row) = gauss_jordan(&mut matrix, column_count);
        let (x_col, y_col) = (column_count, column_count + 1);
        if matrix[next_pivot_row..]
            .iter()
            .any(|row| row[x_col] != 0 || row[y_col] != 0)
        {
            return None; // contradiction
        }

        // Target = root position + offset; the root must be a pivot with no free variables in its row.
        let (root, target_offset) = find_root(&mut parent, &mut offset, target_point);
        let root_column = *column_of_root.get(&root)?;
        let row = &matrix[pivot_row_of_column[root_column]?];
        let pivot_value = row[root_column];
        let has_free_variable = (0..column_count).any(|c| c != root_column && row[c] != 0);
        if has_free_variable || row[x_col] % pivot_value != 0 || row[y_col] % pivot_value != 0 {
            return None; // underdetermined
        }
        Some((
            row[x_col] / pivot_value + target_offset.0,
            row[y_col] / pivot_value + target_offset.1,
        ))
    }
}

pub struct Day;

impl Solution for Day {
    fn part1(&self, input: &str) -> Option<SolvedValue> {
        let (x, y) = Map::from(input).solve("SHOVEL")?;
        Some(format!("{x},{y}").into())
    }

    fn part2(&self, input: &str) -> Option<SolvedValue> {
        let (x, y) = Map::from(input).solve("X")?;
        Some(format!("{x},{y}").into())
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
        assert_eq!(Day.part2(&input), Some("19067,13181".into()));
    }
}
