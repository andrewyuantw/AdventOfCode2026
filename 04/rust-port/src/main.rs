use std::collections::HashMap;
use std::fs;
use std::time::Instant;

// Python: `def is_valid(letter_index_map, curr_guess)`.
// `&HashMap<...>` borrows the map (read-only) instead of copying it.
fn is_valid(letter_index_map: &HashMap<char, Vec<usize>>, curr_guess: usize) -> bool {
    let mut curr_guess_slots: HashMap<usize, char> = HashMap::new();
    // `for (key, values) in map` is like `.items()`. Python dicts keep insertion
    // order and HashMap doesn't, but the answer here doesn't depend on order.
    for (&key, values) in letter_index_map {
        for &value in values {
            let transformed_value = value % curr_guess;
            // `if t in slots and slots[t] != key` becomes `.get()`, which returns
            // an Option: `Some(&c)` if the key is there, `None` if not.
            // `if let ... && cond` (a "let chain", Rust 2024) reads like Python's
            // `and`: the second check only runs if the first matched.
            if let Some(&existing) = curr_guess_slots.get(&transformed_value)
                && existing != key
            {
                return false;
            }
            curr_guess_slots.insert(transformed_value, key);
        }
    }
    true
}

fn find_min_instructions(instruction: &str) -> usize {
    // Like `defaultdict(list)`: `.entry(c).or_default()` creates an empty Vec
    // the first time a letter is seen.
    let mut letter_index_map: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in instruction.chars().enumerate() {
        if c != '?' {
            letter_index_map.entry(c).or_default().push(i);
        }
    }
    // `max(1, len(...))`. In Rust, `.max()` is a method on the number.
    let mut curr_guess = letter_index_map.len().max(1);

    // `while True:` is `loop` in Rust.
    loop {
        if is_valid(&letter_index_map, curr_guess) {
            return curr_guess;
        }
        curr_guess += 1;
    }
}

fn part1(instructions: &[&str]) -> usize {
    // `sum(f(x) for x in xs)` becomes an iterator chain: map, then sum.
    instructions.iter().map(|instruction| find_min_instructions(instruction)).sum()
}

fn part2(instructions: &[&str]) -> usize {
    // `"".join(instructions)` is `.concat()` (`.join("")` also works).
    find_min_instructions(&instructions.concat())
}

type Part = fn(&[&str]) -> usize;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    // `file.read().splitlines()`. `.collect()` gathers the iterator into a Vec.
    let instructions: Vec<&str> = input.lines().collect();

    let parts: [(&str, Part); 2] = [("Part 1", part1), ("Part 2", part2)];
    for (name, part) in parts {
        let start = Instant::now();
        let answer = part(&instructions);
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

// The Python `assert`s live here. Run them with `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(find_min_instructions("o??v???y"), 5);
        assert_eq!(find_min_instructions("??bg?v??"), 4);
        assert_eq!(find_min_instructions("??b?????"), 1);
        assert_eq!(find_min_instructions("???"), 1);
    }
}
