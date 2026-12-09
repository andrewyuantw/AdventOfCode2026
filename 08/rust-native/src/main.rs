use std::time::Instant;

const SEED: &str = "mjncshkq";
const PASSWORD_LENGTH: u64 = 16;
const PART_1_START: u64 = 1405;
const PART_2_START: u64 = PART_1_START + 100_000_000_000_000;

/// The endless password: the seed, then block 0, block 1, block 2, ...
/// where block n is the n+1 characters at positions n..=2n, reversed.
/// Block n starts right after the seed plus blocks 0..n, i.e. at
/// `seed.len() + n(n+1)/2` (a triangular number).
struct Password<'a> {
    seed: &'a [u8],
}

impl Password<'_> {
    /// Character at 0-based `index`, without building the string.
    /// Each step jumps from position ~n²/2 back to ~2n, so even index 1e14
    /// reaches the seed in a handful of iterations.
    fn char_at(&self, mut index: u64) -> char {
        let seed_len = self.seed.len() as u64;
        while index >= seed_len {
            let past_seed = index - seed_len;
            // Largest n with n(n+1)/2 <= past_seed. Solving the quadratic gives
            // n = (sqrt(8x + 1) - 1) / 2; `isqrt` is exact, unlike f64 sqrt.
            let n = ((8 * past_seed + 1).isqrt() - 1) / 2;
            let offset_in_block = past_seed - n * (n + 1) / 2;
            index = 2 * n - offset_in_block;
        }
        self.seed[index as usize] as char
    }

    /// `length` characters starting at 1-based position `start`.
    fn slice(&self, start: u64, length: u64) -> String {
        (start - 1..start - 1 + length).map(|i| self.char_at(i)).collect()
    }
}

fn main() {
    let password = Password { seed: SEED.as_bytes() };
    for (part, start) in [("Part 1", PART_1_START), ("Part 2", PART_2_START)] {
        let timer = Instant::now();
        let answer = password.slice(start, PASSWORD_LENGTH);
        println!("{part}: {answer}  ({:.2?})", timer.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slow, obviously-correct way: actually build the string.
    fn build(seed: &str, length: usize) -> Vec<u8> {
        let mut s = seed.as_bytes().to_vec();
        let mut n = 0;
        while s.len() < length {
            let block: Vec<u8> = s[n..=2 * n].iter().rev().copied().collect();
            s.extend(block);
            n += 1;
        }
        s
    }

    #[test]
    fn matches_brute_force() {
        let password = Password { seed: SEED.as_bytes() };
        let built = build(SEED, 50_000);
        for (i, &expected) in built.iter().enumerate() {
            assert_eq!(password.char_at(i as u64), expected as char, "index {i}");
        }
    }

    #[test]
    fn matches_python() {
        let password = Password { seed: SEED.as_bytes() };
        assert_eq!(password.slice(PART_1_START, PASSWORD_LENGTH), "nscnkhscmqkhsjsc");
        assert_eq!(password.slice(PART_2_START, PASSWORD_LENGTH), "hcsjnmqkkncmqkhs");
    }
}
