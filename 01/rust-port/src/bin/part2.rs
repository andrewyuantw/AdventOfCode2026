use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");

    // Same counting and ranking as part 1 (see part1.rs for comments).
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.parse().expect("line is not a number");
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(_, count)| Reverse(count));

    // The only difference: `.rev()` walks from the end, like Python's [::-1],
    // so this multiplies the three least common values.
    let answer: i64 = ranked.iter().rev().take(3).map(|&(n, _)| n).product();

    println!("{answer}");
}
