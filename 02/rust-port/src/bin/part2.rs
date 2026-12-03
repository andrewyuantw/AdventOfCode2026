use std::collections::HashMap;
use std::fs;
use std::sync::LazyLock;

// Same as part1.rs (see there for comments).
static INDEX_ENCODING: LazyLock<HashMap<char, i64>> = LazyLock::new(|| {
    "roygbv".chars().enumerate().map(|(i, c)| (c, i as i64)).collect()
});

fn find_total_distance(instruction: &str) -> i64 {
    let mut total_distance = 0;
    let mut curr_char = 'r';
    for char in instruction.chars() {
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

// Returns an owned `String` (it builds a new one), unlike the borrowed `&str` it takes.
fn rearrange_instruction(instruction: &str) -> String {
    let attachment_order = "rvbgyo";

    // Like Counter(instruction).
    let mut letter_frequency_map: HashMap<char, usize> = HashMap::new();
    for c in instruction.chars() {
        *letter_frequency_map.entry(c).or_insert(0) += 1;
    }

    // Like `"".join(c * letter_frequency_map[c] for c in attachment_order)`.
    // `.map(...)` is the generator expression, and `.collect()` into a String is the join.
    attachment_order
        .chars()
        .map(|c| {
            // Counter returns 0 for missing keys; a HashMap gives None, so
            // `.unwrap_or(&0)` supplies the 0 ourselves.
            let count = *letter_frequency_map.get(&c).unwrap_or(&0);
            // Like `c * count` in Python. A char can't repeat, so make it a String first.
            c.to_string().repeat(count)
        })
        .collect()
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let instruction = input.lines().next().expect("input is empty");

    let rearranged_instruction = rearrange_instruction(instruction);
    // `&rearranged_instruction` lends the String out as a &str.
    println!("{}", find_total_distance(&rearranged_instruction));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(rearrange_instruction("rybryb"), "rrbbyy");
        assert_eq!(find_total_distance(&rearrange_instruction("rybryb")), 32);
        assert_eq!(rearrange_instruction("vrvbvg"), "rvvvbg");
        assert_eq!(find_total_distance(&rearrange_instruction("vrvbvg")), 33);
        assert_eq!(find_total_distance(&rearrange_instruction("groovyyoyo")), 55);
        assert_eq!(find_total_distance(&rearrange_instruction("roygbvroygbvroygbv")), 103);
    }
}
