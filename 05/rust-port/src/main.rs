use std::collections::{HashSet, VecDeque};
use std::fs;
use std::time::Instant;

// Python: `def generate_possible_new_values(num, cap)`.
// Python reads `buttons` as a global; Rust functions can't see local
// variables from main, so the button list is passed in.
//
// Numbers are `u64` (unsigned 64-bit). Python ints never overflow, but
// nothing here gets close to u64::MAX.
fn generate_possible_new_values(buttons: &[String], num: u64, cap: u64) -> HashSet<u64> {
    let mut possible_values = HashSet::new();
    for button in buttons {
        // `if 'bksp' in button` is `.contains("bksp")`.
        // In Rust, `if`/`else` is an expression, so each branch's last line
        // (no semicolon) is the value that gets stored in `new_value`.
        let new_value = if button.contains("bksp") {
            num / 10 // integer division on integers, like Python's //
        } else if button.contains("oct") {
            // `int(oct(num)[2:])`: format with `{:o}` (no "0o" prefix to strip),
            // then `.parse()` is `int(...)`. `.unwrap()` panics if it isn't a number.
            format!("{num:o}").parse().unwrap()
        } else if button.contains("->") {
            // `a, b = button.split("->")`. `split_once` returns an Option of a
            // pair, since the separator might not be there.
            let (a, b) = button.split_once("->").unwrap();
            num.to_string().replace(a, b).parse().unwrap()
        } else if button.contains('/') {
            let (_, a) = button.split_once('/').unwrap();
            num / a.parse::<u64>().unwrap()
        } else if button.contains('*') {
            let (_, a) = button.split_once('*').unwrap();
            num * a.parse::<u64>().unwrap()
        } else {
            let a: u64 = button.parse().unwrap();
            10 * num + a
        };
        if new_value <= cap {
            possible_values.insert(new_value);
        }
    }
    possible_values
}

// Part 1: At most three button presses
fn part1(buttons: &[String]) -> u64 {
    // `deque([(0, 0)])`. VecDeque is Rust's deque.
    let mut bfs = VecDeque::from([(0u64, 0u32)]);
    let mut visited = HashSet::from([0u64]);
    // `while bfs:` + `popleft()` becomes `while let Some(...) = pop_front()`:
    // the loop runs until pop_front returns None (queue empty).
    while let Some((curr, num_buttons_pressed)) = bfs.pop_front() {
        // `float('inf')` has no integer version. u64::MAX means "no cap".
        let new_values = generate_possible_new_values(buttons, curr, u64::MAX);
        for value in new_values {
            // `if value not in visited: visited.add(value)` in one call:
            // `.insert()` returns true only if the value was new.
            if visited.insert(value) && num_buttons_pressed <= 1 {
                bfs.push_back((value, num_buttons_pressed + 1));
            }
        }
    }
    visited.iter().sum()
}

// Part 2: Only limit is 4 digit display
fn part2(buttons: &[String]) -> u64 {
    let mut bfs = VecDeque::from([0u64]);
    let mut visited = HashSet::from([0u64]);
    while let Some(curr) = bfs.pop_front() {
        for value in generate_possible_new_values(buttons, curr, 9999) {
            if visited.insert(value) {
                bfs.push_back(value);
            }
        }
    }
    visited.iter().sum()
}

// `[token[1:-1] for token in line.split(" ")]`. Slicing a &str by byte range
// works like Python slicing, as long as the input is ASCII.
fn parse(input: &str) -> Vec<String> {
    input
        .lines()
        .next()
        .unwrap()
        .split(' ')
        .map(|token| token[1..token.len() - 1].to_string())
        .collect()
}

type Part = fn(&[String]) -> u64;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let buttons = parse(&input);

    let parts: [(&str, Part); 2] = [("Part 1", part1), ("Part 2", part2)];
    for (name, part) in parts {
        let start = Instant::now();
        let answer = part(&buttons);
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part1(&buttons), 4268);
        assert_eq!(part2(&buttons), 35332647);
    }
}
