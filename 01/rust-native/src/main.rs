use std::cmp::Reverse;
use std::fs;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let ranked = rank_by_frequency(&input);

    let part1: i64 = ranked[..3].iter().product();
    let part2: i64 = ranked[ranked.len() - 3..].iter().product();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

/// Distinct values in `input`, most frequent first.
fn rank_by_frequency(input: &str) -> Vec<i64> {
    let mut nums: Vec<i64> = input
        .lines()
        .map(|line| line.parse().expect("line is not a number"))
        .collect();
    nums.sort_unstable();

    // After sorting, equal values sit next to each other: [1, 1, 1, 4, 4, 9]
    // chunk_by splits them into runs:                     [1, 1, 1], [4, 4], [9]
    let mut groups: Vec<(usize, i64)> = nums
        .chunk_by(|a, b| a == b)
        .map(|run| (run.len(), run[0]))
        .collect();
    groups.sort_unstable_by_key(|&(count, _)| Reverse(count));

    groups.into_iter().map(|(_, n)| n).collect()
}
