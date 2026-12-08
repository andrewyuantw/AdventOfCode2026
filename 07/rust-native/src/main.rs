use std::collections::HashMap;
use std::fs;
use std::time::Instant;
use z3::{SatResult, Solver, ast::Real};

/// One instruction line, parsed. Borrowing `&str` names from the input means
/// no String allocations while parsing.
#[derive(Debug, PartialEq)]
enum Rule<'a> {
    At(i64, i64),
    Offset { dx: i64, dy: i64, from: &'a str },
    Between(&'a str, &'a str),
}

fn parse_line(line: &str) -> (&str, Rule<'_>) {
    let pair = |s: &str| {
        let (a, b) = s.split_once(',').expect("x,y");
        (a.parse().expect("int"), b.parse().expect("int"))
    };
    let (name, rule) = line.split_once(" is ").expect("NAME is ...");
    let rule = if let Some(at) = rule.strip_prefix("at ") {
        let (x, y) = pair(at);
        Rule::At(x, y)
    } else if let Some(ends) = rule.strip_prefix("between ") {
        let (a, b) = ends.split_once(" and ").expect("between A and B");
        Rule::Between(a, b)
    } else {
        let (delta, from) = rule.split_once(" from ").expect("dx,dy from REF");
        let (dx, dy) = pair(delta);
        Rule::Offset { dx, dy, from }
    };
    (name, rule)
}

/// A location's unknown coordinates as z3 variables.
#[derive(Clone)]
struct Point {
    x: Real,
    y: Real,
}

#[derive(Debug, PartialEq)]
enum LocateError {
    Contradiction,
    Underdetermined,
}

/// Every instruction as a z3 constraint. Duplicate definitions and names that
/// are only ever referenced need no special casing: they're just more
/// constraints or more variables.
struct Map<'a> {
    solver: Solver,
    points: HashMap<&'a str, Point>,
}

impl<'a> Map<'a> {
    fn parse(input: &'a str) -> Self {
        let mut map = Map { solver: Solver::new(), points: HashMap::new() };
        let int = |n: i64| Real::from_rational(n, 1);
        for (name, rule) in input.lines().map(parse_line) {
            let p = map.point(name);
            // x and y obey identical rules, so state each rule once per axis.
            let axes = |p: &Point| [p.x.clone(), p.y.clone()];
            let constraints: Vec<_> = match rule {
                Rule::At(x, y) => vec![p.x.eq(int(x)), p.y.eq(int(y))],
                Rule::Offset { dx, dy, from } => {
                    let r = map.point(from);
                    vec![p.x.eq(r.x + int(dx)), p.y.eq(r.y + int(dy))]
                }
                Rule::Between(a, b) => {
                    let (a, b) = (map.point(a), map.point(b));
                    // 2·mid = a + b keeps everything multiplication-only
                    (axes(&p).into_iter().zip(axes(&a)).zip(axes(&b)))
                        .map(|((m, a), b)| (m * int(2)).eq(a + b))
                        .collect()
                }
            };
            constraints.iter().for_each(|c| map.solver.assert(c));
        }
        map
    }

    /// The z3 variables for `name`, created on first sight. Cloning a z3 AST
    /// only bumps a reference count.
    fn point(&mut self, name: &'a str) -> Point {
        self.points
            .entry(name)
            .or_insert_with(|| Point { x: Real::new_const(format!("{name}.x")), y: Real::new_const(format!("{name}.y")) })
            .clone()
    }

    /// Solves for `name` and proves the answer is the only one: z3 returns
    /// *a* model, so we ask again with "anything but that" and expect unsat.
    fn locate(&self, name: &str) -> Result<(i64, i64), LocateError> {
        let p = &self.points[name];
        if self.solver.check() != SatResult::Sat {
            return Err(LocateError::Contradiction);
        }
        let model = self.solver.get_model().expect("sat has a model");
        let x = model.eval(&p.x, true).expect("x evaluates");
        let y = model.eval(&p.y, true).expect("y evaluates");

        // push/pop scopes the extra constraint so the solver can be reused.
        self.solver.push();
        self.solver.assert(p.x.ne(&x) | p.y.ne(&y));
        let unique = self.solver.check() == SatResult::Unsat;
        self.solver.pop(1).expect("matching push");
        if !unique {
            return Err(LocateError::Underdetermined);
        }

        let whole = |r: Real| match r.as_rational() {
            Some((n, 1)) => n,
            other => panic!("expected an integer coordinate, got {other:?}"),
        };
        Ok((whole(x), whole(y)))
    }
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let map = Map::parse(&input);

    for (part, target) in [("Part 1", "SHOVEL"), ("Part 2", "X")] {
        let start = Instant::now();
        let (x, y) = map.locate(target).expect("solvable");
        println!("{part}: {x},{y}  ({:.2?})", start.elapsed());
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
    fn parses_each_rule() {
        assert_eq!(parse_line("B is +17,-161 from A"), ("B", Rule::Offset { dx: 17, dy: -161, from: "A" }));
        assert_eq!(parse_line("D is between E and B"), ("D", Rule::Between("E", "B")));
        assert_eq!(parse_line("F is at 9960,13817"), ("F", Rule::At(9960, 13817)));
    }

    #[test]
    fn part1_example() {
        assert_eq!(Map::parse(EXAMPLE).locate("SHOVEL"), Ok((10185, 13797)));
    }

    #[test]
    fn loose_location_is_underdetermined() {
        // G and H are only tied to each other, never to an anchor.
        assert_eq!(Map::parse(EXAMPLE).locate("G"), Err(LocateError::Underdetermined));
    }

    #[test]
    fn simultaneous_constraints() {
        // No single line resolves A or B; together they pin A = 6 (B = 10).
        let input = "A is between B and C\nB is +4,+0 from A\nC is at 2,0";
        assert_eq!(Map::parse(input).locate("A"), Ok((6, 0)));
    }

    #[test]
    fn contradiction() {
        assert_eq!(Map::parse("A is at 1,1\nA is at 2,2").locate("A"), Err(LocateError::Contradiction));
    }
}
