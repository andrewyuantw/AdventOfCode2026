use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn main() {
    // Like Python's open(...).read(). `expect` crashes with this message if reading fails.
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");

    // Like Counter(lines): map each number to how many times it appears.
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.parse().expect("line is not a number");
        *counts.entry(n).or_insert(0) += 1;
    }

    // Like most_common(): highest count first. The puzzle guarantees no ties
    // at the cutoff, so the order among equal counts doesn't matter.
    let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(_, count)| Reverse(count));

    // Multiply the three most common values.
    let answer: i64 = ranked.iter().take(3).map(|&(n, _)| n).product();

    println!("{answer}");
}
