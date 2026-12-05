use std::fs;
use std::time::Instant;

/// The letters we know, as (index, byte) pairs. `?` is dropped.
///
/// Working on bytes (`u8`) instead of `char`s is the usual Rust move when the
/// input is plain ASCII: no UTF-8 decoding, and a byte fits in an array slot.
fn known_letters(instruction: &[u8]) -> Vec<(usize, u8)> {
    instruction
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b != b'?')
        .map(|(i, &b)| (i, b))
        .collect()
}

/// Does a repeating pattern of length `period` explain every known letter?
///
/// `slots` is a reused buffer: slot k holds the letter seen at some index
/// with `index % period == k`, or 0 for "nothing yet". A Vec indexed by k
/// replaces the Python dict; no hashing needed, since slots are 0..period.
fn fits(known: &[(usize, u8)], period: usize, slots: &mut Vec<u8>) -> bool {
    slots.clear();
    slots.resize(period, 0);
    known.iter().all(|&(i, b)| {
        let slot = &mut slots[i % period];
        if *slot == 0 {
            *slot = b;
        }
        *slot == b
    })
}

fn min_period(instruction: &[u8]) -> usize {
    let known = known_letters(instruction);

    // Lower bound: each distinct letter needs its own slot. Six possible
    // letters means a 256-entry bool table is simpler than a HashSet.
    let mut present = [false; 256];
    for &(_, b) in &known {
        present[b as usize] = true;
    }
    let distinct = present.iter().filter(|&&p| p).count();

    // `period == len` always fits (one index per slot), so `find` always
    // succeeds on a non-empty line; `unwrap_or` covers an empty one.
    let mut slots = Vec::new();
    (distinct.max(1)..=instruction.len())
        .find(|&p| fits(&known, p, &mut slots))
        .unwrap_or(1)
}

fn timed<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{name}: {answer}  ({:.2?})", start.elapsed());
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    timed("Part 1", || lines.iter().map(|l| min_period(l)).sum::<usize>());
    timed("Part 2", || min_period(&lines.concat()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(min_period(b"o??v???y"), 5);
        assert_eq!(min_period(b"??bg?v??"), 4);
        assert_eq!(min_period(b"??b?????"), 1);
        assert_eq!(min_period(b"???"), 1);
    }
}
