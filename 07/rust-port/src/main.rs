use std::collections::HashMap;
use std::fs;
use std::time::Instant;
// `from z3 import Real, Solver, sat`
use z3::{SatResult, Solver, ast::Real};

// ---------------------------------------------------------------------------
// Tokenizers: same as the Python. `split_once` is `a, b = s.split(sep)` for
// exactly one separator; it returns None if the separator is missing.
// ---------------------------------------------------------------------------

fn tokenize_is_line(line: &str) -> (&str, i64, i64) {
    let (id, coordinate) = line.split_once(" is at ").unwrap();
    let (x, y) = coordinate.split_once(',').unwrap();
    (id, x.parse().unwrap(), y.parse().unwrap())
}

fn tokenize_from_line(line: &str) -> (&str, &str, i64, i64) {
    let (id, rest_of_line) = line.split_once(" is ").unwrap();
    let (coordinate, reference_id) = rest_of_line.split_once(" from ").unwrap();
    let (dx, dy) = coordinate.split_once(',').unwrap();
    // Python's int("+17") accepts the leading '+', and so does Rust's parse.
    (id, reference_id, dx.parse().unwrap(), dy.parse().unwrap())
}

fn tokenize_between_line(line: &str) -> (&str, &str, &str) {
    let (id, rest_of_line) = line.split_once(" is between ").unwrap();
    let (ref1, ref2) = rest_of_line.split_once(" and ").unwrap();
    (id, ref1, ref2)
}

// Python's z3 turns a plain int into a z3 number automatically in `x == ref_x + 5`.
// The Rust crate doesn't, so numbers are wrapped explicitly: n/1 as an exact rational.
fn num(n: i64) -> Real {
    Real::from_rational(n, 1)
}

// The Python's module-level globals, bundled into a struct.
struct Puzzle<'a> {
    // dependency_graph[key] = [values] -> this means to find the coordinate of 'key',
    // we need to have found all coordinates of values
    dependency_graph: HashMap<&'a str, Vec<&'a str>>,
    delta_map: HashMap<&'a str, (i64, i64)>,
    known_coordinates: HashMap<&'a str, (i64, i64)>,
    // Part 2: every line also becomes a z3 constraint on that location's (x, y)
    solver: Solver,
    z3_coordinates: HashMap<&'a str, (Real, Real)>,
}

impl<'a> Puzzle<'a> {
    // Returns clones: a z3 `Real` is a cheap handle (reference-counted pointer into
    // z3's memory), like a Python object reference, so cloning doesn't copy the AST.
    fn z3_coordinate(&mut self, id: &'a str) -> (Real, Real) {
        self.z3_coordinates
            .entry(id)
            .or_insert_with(|| (Real::new_const(format!("{id}_x")), Real::new_const(format!("{id}_y"))))
            .clone()
    }

    fn parse(input: &'a str) -> Puzzle<'a> {
        let mut puzzle = Puzzle {
            dependency_graph: HashMap::new(),
            delta_map: HashMap::new(),
            known_coordinates: HashMap::new(),
            solver: Solver::new(),
            z3_coordinates: HashMap::new(),
        };
        for line in input.lines() {
            if line.contains("from") {
                let (id, reference_id, dx, dy) = tokenize_from_line(line);
                // `defaultdict(list)[id].append(...)` is `entry(id).or_default().push(...)`.
                puzzle.dependency_graph.entry(id).or_default().push(reference_id);
                puzzle.delta_map.insert(id, (dx, dy));

                let ((x, y), (ref_x, ref_y)) = (puzzle.z3_coordinate(id), puzzle.z3_coordinate(reference_id));
                // Python's `x == ...` is overloaded to build a constraint; in Rust `==`
                // must return a plain bool, so z3 uses a method: `x.eq(...)`.
                puzzle.solver.assert(x.eq(ref_x + num(dx)));
                puzzle.solver.assert(y.eq(ref_y + num(dy)));
            } else if line.contains("between") {
                let (id, ref1, ref2) = tokenize_between_line(line);
                puzzle.dependency_graph.entry(id).or_default().extend([ref1, ref2]);

                let ((x, y), (x1, y1), (x2, y2)) =
                    (puzzle.z3_coordinate(id), puzzle.z3_coordinate(ref1), puzzle.z3_coordinate(ref2));
                // "halfway between" written as 2 * mid = a + b to avoid division
                puzzle.solver.assert((x * num(2)).eq(x1 + x2));
                puzzle.solver.assert((y * num(2)).eq(y1 + y2));
            } else {
                let (id, x, y) = tokenize_is_line(line);
                puzzle.known_coordinates.insert(id, (x, y));

                let (z3_x, z3_y) = puzzle.z3_coordinate(id);
                puzzle.solver.assert(z3_x.eq(num(x)));
                puzzle.solver.assert(z3_y.eq(num(y)));
            }
        }
        puzzle
    }

    // Python's `/` turns ints into floats, so this returns f64 like the Python.
    fn evaluate_coordinate(&self, id: &str) -> (f64, f64) {
        if let Some(&(x, y)) = self.known_coordinates.get(id) {
            return (x as f64, y as f64);
        }
        let dependencies = &self.dependency_graph[id];
        match dependencies.len() {
            1 => {
                let (old_x, old_y) = self.evaluate_coordinate(dependencies[0]);
                let (dx, dy) = self.delta_map[id];
                (old_x + dx as f64, old_y + dy as f64)
            }
            2 => {
                let (x1, y1) = self.evaluate_coordinate(dependencies[0]);
                let (x2, y2) = self.evaluate_coordinate(dependencies[1]);
                ((x1 + x2) / 2.0, (y1 + y2) / 2.0)
            }
            // Python falls through and returns None here; Rust makes us say so.
            n => panic!("{id} has {n} dependencies"),
        }
    }

    // Unlike evaluate_coordinate, z3 solves all the constraints at once, so it also
    // handles locations that only get pinned down by several lines together (like X)
    fn solve_coordinate(&self, id: &str) -> (Real, Real) {
        assert_eq!(self.solver.check(), SatResult::Sat);
        let model = self.solver.get_model().unwrap();
        let (x, y) = &self.z3_coordinates[id];
        // `true` = "model completion": give a value even to unconstrained variables.
        (model.eval(x, true).unwrap(), model.eval(y, true).unwrap())
    }
}

fn part1(puzzle: &Puzzle) -> String {
    // `{:?}` (Debug) prints 17845.0 like Python's float repr.
    let (x, y) = puzzle.evaluate_coordinate("SHOVEL");
    format!("({x:?}, {y:?})")
}

fn part2(puzzle: &Puzzle) -> String {
    // Python's z3 prints a whole-number Real as "11957"; the Rust crate prints "11957.0".
    // `as_rational` gives (numerator, denominator), so print just the numerator when it's whole.
    let show = |r: Real| match r.as_rational() {
        Some((n, 1)) => n.to_string(),
        _ => r.to_string(),
    };
    let (x, y) = puzzle.solve_coordinate("X");
    format!("({}, {})", show(x), show(y))
}

type Part = fn(&Puzzle) -> String;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let puzzle = Puzzle::parse(&input);

    let parts: [(&str, Part); 2] = [("Part 1", part1), ("Part 2", part2)];
    for (name, part) in parts {
        let start = Instant::now();
        let answer = part(&puzzle);
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Puzzle::parse(EXAMPLE)), "(10185.0, 13797.0)");
    }

    #[test]
    fn z3_matches_part1_example() {
        let (x, y) = Puzzle::parse(EXAMPLE).solve_coordinate("SHOVEL");
        // `as_rational` gives (numerator, denominator).
        assert_eq!((x.as_rational(), y.as_rational()), (Some((10185, 1)), Some((13797, 1))));
    }
}
