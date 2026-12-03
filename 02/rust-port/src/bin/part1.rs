use std::collections::HashMap;
use std::fs;
use std::sync::LazyLock;

// Like Python's module-level `index_encoding = {c: i for i, c in enumerate("roygbv")}`.
// Rust can't build a HashMap at compile time, so a global one is wrapped in
// LazyLock: it is built the first time it's used, then reused after that.
// `.enumerate()` gives (i, c) pairs like Python's; `.collect()` gathers them into the map.
static INDEX_ENCODING: LazyLock<HashMap<char, i64>> = LazyLock::new(|| {
    "roygbv".chars().enumerate().map(|(i, c)| (c, i as i64)).collect()
});

// `&str` is a borrowed string: the function reads it without taking ownership.
fn find_total_distance(instruction: &str) -> i64 {
    let mut total_distance = 0;
    let mut curr_char = 'r';
    // Like `for char in instruction:`. Rust strings aren't directly iterable;
    // `.chars()` asks for them one character at a time.
    for char in instruction.chars() {
        // `[&key]` is like Python's `dict[key]`: it panics if the key is missing.
        let curr_char_index = INDEX_ENCODING[&curr_char];
        let mut next_char_index = INDEX_ENCODING[&char];
        if next_char_index <= curr_char_index {
            next_char_index += 6;
        }
        total_distance += next_char_index - curr_char_index;
        curr_char = char;
    }
    total_distance
}

fn main() {
    // Like `file.read().splitlines()[0]`.
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let instruction = input.lines().next().expect("input is empty");

    println!("{}", find_total_distance(instruction));
}

// Like the asserts at the bottom of solution.py. Run them with `cargo test`.
// `#[cfg(test)]` means this block is only compiled for tests, not `cargo run`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(find_total_distance("obbvb"), 16);
        assert_eq!(find_total_distance("roygbv"), 11);
        assert_eq!(find_total_distance("vbgyor"), 30);
        assert_eq!(find_total_distance("vvvvvv"), 35);
    }
}
