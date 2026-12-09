use std::time::Instant;

// Python module-level constants. `&str` is a borrowed string; a string literal
// lives for the whole program. Integers need a type: u64 holds 1e14 easily.
const SEED: &str = "mjncshkq";
const START_1: u64 = 1405;
const LENGTH: u64 = 16;

const PART_2_BUFFER: u64 = 100_000_000_000_000; // `_` separators are allowed in Rust numbers
const START_2: u64 = START_1 + PART_2_BUFFER;

// Python's `/` always makes a float, so `get_index_given_n` returns e.g. 1413.0.
// n * (n + 1) is always even, so integer division gives the exact same value
// and the rest of the code can stay in integers (no `int(...)` casts needed).
fn get_index_given_n(n: u64) -> u64 {
    (n * (n + 1)) / 2 + SEED.len() as u64
}

// Here, I am doing len(seed) + (n * (n + 1) / 2)
fn find_lowest_n_value_before_index(index: u64) -> u64 {
    let x = index - SEED.len() as u64;
    // `int((2 * x) ** 0.5)`: convert to f64, take sqrt, truncate back to an integer.
    let mut starting_guess = ((2 * x) as f64).sqrt() as u64 + 1;
    while get_index_given_n(starting_guess) > index {
        starting_guess -= 1;
    }
    starting_guess
}

// Returns a `char`. Python's `SEED[index]` returns a 1-letter string; in Rust,
// strings can't be indexed by position (they're UTF-8), so we index the bytes:
// `SEED.as_bytes()[i]` is a u8, and `as char` turns it into a character.
fn find_characters_at_password_index(index: u64) -> char {
    if index < SEED.len() as u64 {
        return SEED.as_bytes()[index as usize] as char;
    }
    let n = find_lowest_n_value_before_index(index);
    let n_ending_index = get_index_given_n(n + 1) - 1;
    let num_back_from_ending_index = n_ending_index - index;
    find_characters_at_password_index(n + num_back_from_ending_index)
}

// `"".join([f(i) for i in range(a, b)])`: a range, `.map()` over it, and
// `.collect()` into a String, which joins the chars together.
fn password_from(start: u64) -> String {
    (start - 1..start + LENGTH - 1).map(find_characters_at_password_index).collect()
}

fn main() {
    for (name, start) in [("Part 1", START_1), ("Part 2", START_2)] {
        let timer = Instant::now();
        let answer = password_from(start);
        println!("{name}: {answer}  ({:.2?})", timer.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_comes_first() {
        let start: String = (0..SEED.len() as u64).map(find_characters_at_password_index).collect();
        assert_eq!(start, SEED);
    }

    #[test]
    fn matches_python() {
        assert_eq!(password_from(START_1), "nscnkhscmqkhsjsc");
        assert_eq!(password_from(START_2), "hcsjnmqkkncmqkhs");
    }
}
