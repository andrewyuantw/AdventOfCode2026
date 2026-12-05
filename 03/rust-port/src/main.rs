use std::collections::{HashMap, HashSet};
use std::fs;
use std::time::Instant;

// Like `a * 10000000 + b`. Rust allows `_` as a digit separator, so the
// constant is easier to read. (A `(i64, i64)` tuple would also work as a set
// key in Rust, just like in Python.)
fn hash_coordinate(a: i64, b: i64) -> i64 {
    a * 10_000_000 + b
}

// The parsed input. In Python, part1/part2 are nested functions that see
// these variables from the enclosing scope. Rust functions can't capture like
// that, so the two collections are passed in explicitly.
struct Forest {
    tree_locations: HashSet<i64>,
    // Like `defaultdict(list)`: row number -> sorted column numbers.
    tree_location_by_line: HashMap<i64, Vec<i64>>,
}

fn parse(input: &str) -> Forest {
    let mut tree_locations = HashSet::new();
    let mut tree_location_by_line: HashMap<i64, Vec<i64>> = HashMap::new();
    // `.lines()` is `splitlines()`; `.enumerate()` is the same as Python's.
    for (line_number, line) in input.lines().enumerate() {
        for (char_number, c) in line.chars().enumerate() {
            if c == '#' {
                // enumerate gives `usize` (unsigned); cast to i64 because the
                // corner math later can go negative (y1 - dx in part 2).
                let (x, y) = (line_number as i64, char_number as i64);
                tree_locations.insert(hash_coordinate(x, y));
                // `.entry(k).or_default()` is how you get defaultdict behavior:
                // it creates an empty Vec the first time a row is seen.
                tree_location_by_line.entry(x).or_default().push(y);
            }
        }
    }
    // `.values_mut()` hands out mutable references so we can sort in place.
    for row in tree_location_by_line.values_mut() {
        row.sort();
    }
    Forest { tree_locations, tree_location_by_line }
}

fn find_potential_corners_to_right(forest: &Forest, x: i64, y: i64) -> Vec<(i64, i64)> {
    let mut ret = Vec::new();
    // `&forest.tree_location_by_line[&x]` panics on a missing key, unlike
    // defaultdict. That's fine here: x always comes from an existing row.
    for &y_candidate in &forest.tree_location_by_line[&x] {
        if y_candidate > y {
            ret.push((x, y_candidate));
        }
    }
    ret
}

fn part1(forest: &Forest) -> i64 {
    let mut total_squares = 0;
    // `for (&x1, row)` destructures each (key, value) pair, like `.items()`.
    for (&x1, row) in &forest.tree_location_by_line {
        for &y1 in row {
            let possible_candidates = find_potential_corners_to_right(forest, x1, y1);
            for (x2, y2) in possible_candidates {
                let delta = y2 - y1;
                let candidate_corner_1 = hash_coordinate(x1 + delta, y1);
                let candidate_corner_2 = hash_coordinate(x2 + delta, y2);
                if forest.tree_locations.contains(&candidate_corner_1)
                    && forest.tree_locations.contains(&candidate_corner_2)
                {
                    total_squares += 1;
                }
            }
        }
    }
    total_squares
}

fn find_potential_corners_to_right_and_bottom(forest: &Forest, x: i64, y: i64) -> Vec<(i64, i64)> {
    let mut ret = Vec::new();
    // Iterating the map directly gives (key, value) pairs, which saves the
    // second lookup that `tree_location_by_line[x_candidate]` does in Python.
    for (&x_candidate, row) in &forest.tree_location_by_line {
        if x_candidate >= x {
            for &y_candidate in row {
                if y_candidate > y {
                    ret.push((x_candidate, y_candidate));
                }
            }
        }
    }
    ret
}

fn part2(forest: &Forest) -> i64 {
    let mut total_squares = 0;
    for (&x1, row) in &forest.tree_location_by_line {
        for &y1 in row {
            let possible_candidates = find_potential_corners_to_right_and_bottom(forest, x1, y1);
            for (x2, y2) in possible_candidates {
                // Like `dx, dy = abs(x1 - x2), abs(y1 - y2)`: tuple unpacking works the same.
                let (dx, dy) = ((x1 - x2).abs(), (y1 - y2).abs());
                let candidate_corner_1 = hash_coordinate(x1 + dy, y1 - dx);
                let candidate_corner_2 = hash_coordinate(x2 + dy, y2 - dx);
                if forest.tree_locations.contains(&candidate_corner_1)
                    && forest.tree_locations.contains(&candidate_corner_2)
                {
                    total_squares += 1;
                }
            }
        }
    }
    total_squares
}

// `fn(&Forest) -> i64` is the type "a function taking &Forest and returning i64".
// A `type` alias gives it a short name, like a type alias in Python's typing module.
type Part = fn(&Forest) -> i64;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let forest = parse(&input);

    // Like the Python `for name, part in (("Part 1", part1), ("Part 2", part2)):`.
    // Functions are values in Rust too, so both fit in one array (see `Part` above).
    let parts: [(&str, Part); 2] = [("Part 1", part1), ("Part 2", part2)];
    for (name, part) in parts {
        // Like `time.perf_counter()`: `Instant::now()` marks a start, `.elapsed()` gives a Duration.
        let start = Instant::now();
        let answer = part(&forest);
        // `{:.2?}` pretty-prints a Duration with units, e.g. "1.23ms".
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&parse("#...#\n.....\n.....\n.....\n#...#")), 1);
        assert_eq!(part1(&parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#")), 1);
        assert_eq!(part1(&parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#")), 5);
        assert_eq!(part1(&parse(&["#####"; 5].join("\n"))), 30);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&parse(".#...\n....#\n.....\n#....\n...#.")), 1);
        assert_eq!(part2(&parse("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#")), 6);
        assert_eq!(part2(&parse("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..")), 6);
        assert_eq!(part2(&parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#")), 5);
        assert_eq!(part2(&parse(&["#######"; 7].join("\n"))), 196);
    }
}
