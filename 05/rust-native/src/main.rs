use std::collections::HashSet;
use std::fs;
use std::str::FromStr;
use std::time::Instant;

/// One microwave button, parsed once.
///
/// An enum with data is the Rust way to say "one of these kinds, each with its
/// own fields". The Python version re-checks strings (`'oct' in button`) on
/// every press. Here the check happens once in `from_str`, and `press` is a
/// `match` the compiler checks covers every kind.
#[derive(Debug, Clone)]
enum Button {
    /// Append the digits `value`. `scale` is 10^(number of digits), so
    /// appending is `n * scale + value`, with no string work.
    Append { value: u64, scale: u64 },
    Mul(u64),
    Div(u64),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    /// Implementing `FromStr` is what makes `"[*7]".parse::<Button>()` work.
    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let bad = || format!("bad button: {token}");
        let label = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(bad)?;
        let num = |s: &str| s.parse::<u64>().map_err(|_| bad());

        Ok(match label {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if label.contains("->") => {
                let (from, to) = label.split_once("->").unwrap();
                Button::Replace { from: from.into(), to: to.into() }
            }
            _ if label.starts_with('*') => Button::Mul(num(&label[1..])?),
            _ if label.starts_with('/') => Button::Div(num(&label[1..])?),
            _ => Button::Append { value: num(label)?, scale: 10u64.pow(label.len() as u32) },
        })
    }
}

impl Button {
    fn press(&self, n: u64) -> u64 {
        match self {
            Button::Append { value, scale } => n * scale + value,
            Button::Mul(k) => n * k,
            Button::Div(k) => n / k,
            // Digits are ASCII, so a String replace is the simplest correct
            // version. It also handles multi-digit patterns like [12->3].
            Button::Replace { from, to } => n.to_string().replace(from, to).parse().unwrap(),
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Bksp => n / 10,
        }
    }
}

/// Part 1: grow the reachable set one press at a time, three times.
/// Only numbers that are new this round (the frontier) get expanded.
fn part1(buttons: &[Button]) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &n in &frontier {
            for b in buttons {
                let m = b.press(n);
                if seen.insert(m) {
                    next.push(m);
                }
            }
        }
        frontier = next;
    }
    seen.iter().sum()
}

/// Part 2: the screen caps values at 9999, so there are only 10,000
/// possible states. A `[bool; 10_000]` array replaces the HashSet: "seen?" is
/// one array index, no hashing. Any search order finds the same set, so a
/// Vec used as a stack (DFS) is enough; no VecDeque needed.
fn part2(buttons: &[Button]) -> u64 {
    const CAP: u64 = 9999;
    let mut seen = [false; CAP as usize + 1];
    seen[0] = true;
    let mut stack = vec![0];
    while let Some(n) = stack.pop() {
        for b in buttons {
            let m = b.press(n);
            if m <= CAP && !seen[m as usize] {
                seen[m as usize] = true;
                stack.push(m);
            }
        }
    }
    (0..=CAP).filter(|&m| seen[m as usize]).sum()
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|t| t.parse().expect("valid button"))
        .collect()
}

fn timed<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{name}: {answer}  ({:.2?})", start.elapsed());
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let buttons = parse(&input);

    timed("Part 1", || part1(&buttons));
    timed("Part 2", || part2(&buttons));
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

    #[test]
    fn single_presses() {
        let press = |button: &str, n| button.parse::<Button>().unwrap().press(n);
        assert_eq!(press("[3]", 0), 3);
        assert_eq!(press("[3]", 3), 33);
        assert_eq!(press("[12]", 5), 512);
        assert_eq!(press("[*11]", 123), 1353);
        assert_eq!(press("[/7]", 118), 16);
        assert_eq!(press("[1->8]", 101), 808);
        assert_eq!(press("[0->8]", 0), 8);
        assert_eq!(press("[oct]", 123), 173);
        assert_eq!(press("[bksp]", 26), 2);
        assert_eq!(press("[bksp]", 2), 0);
    }
}
