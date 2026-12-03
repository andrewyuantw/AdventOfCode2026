use std::fs;
use std::iter;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let program = parse(input.trim());

    println!("Part 1: {}", total_distance(&program));
    println!("Part 2: {}", total_distance(&rearrange(&program)));
}

/// Turns "roygbv" letters into positions 0..=5 on the waypoint loop.
fn parse(s: &str) -> Vec<u8> {
    s.bytes()
        .map(|b| match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!("unknown color {:?}", b as char),
        })
        .collect()
}

/// Steps forward from color `from` to the next waypoint of color `to`: always 1..=6.
/// The `+ 5` keeps the subtraction from going below zero (u8 can't be negative).
fn step(from: u8, to: u8) -> u32 {
    u32::from((to + 5 - from) % 6 + 1)
}

fn total_distance(program: &[u8]) -> u32 {
    // Pair every instruction with the color the robot is standing on before it:
    //   starts:  r, p0, p1, p2, ...
    //   targets: p0, p1, p2, p3, ...
    // `zip` stops when the shorter side runs out, so the extra last start is dropped.
    let starts = iter::once(&0).chain(program);
    starts.zip(program).map(|(&from, &to)| step(from, to)).sum()
}

/// The greedy order is r, v, b, g, y, o: from wherever the robot is, its own
/// color is 6 away, the color just behind it is 5, and so on. Starting at red
/// and using up each color before moving one step back keeps every move maximal.
/// So sorting by "how far behind red" does the rearranging: r=0, v=1, b=2, ...
fn rearrange(program: &[u8]) -> Vec<u8> {
    let mut sorted = program.to_vec();
    sorted.sort_unstable_by_key(|&c| (6 - c) % 6);
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(total_distance(&parse("obbvb")), 16);
        assert_eq!(total_distance(&parse("roygbv")), 11);
        assert_eq!(total_distance(&parse("vbgyor")), 30);
        assert_eq!(total_distance(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(rearrange(&parse("rybryb")), parse("rrbbyy"));
        assert_eq!(rearrange(&parse("vrvbvg")), parse("rvvvbg"));
        let best = |s| total_distance(&rearrange(&parse(s)));
        assert_eq!(best("rybryb"), 32);
        assert_eq!(best("vrvbvg"), 33);
        assert_eq!(best("groovyyoyo"), 55);
        assert_eq!(best("roygbvroygbvroygbv"), 103);
    }
}
