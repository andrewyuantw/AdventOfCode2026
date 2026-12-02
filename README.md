# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026).

## Authorship

- **Python** (`*.py`): written by me.
- **Rust port** (`*/rust-port/`): line-by-line ports of my Python solutions by Claude.
- **Native Rust** (`*/rust-native/`): written by Claude from scratch in idiomatic Rust.

I'm using this as an opportunity to learn Rust, so each day I will try to generate both Rust folders with help from Claude. The port shows how my Python maps onto Rust syntax, but I found it bends to match Python unnecessarily. The native version shows how to approach the same problem with a Rust-first mindset. I think having both is useful.

## Running

Each day lives in its own folder (`01/`, `02/`, ...). Puzzle inputs aren't committed, so put yours in that day's folder as `input.txt`.

```sh
cd 01
python3 solution.py                                  # Python, part 1
python3 solution2.py                                 # Python, part 2
cd rust-port   && cargo run -q --bin part1 && cargo run -q --bin part2 && cd ..
cd rust-native && cargo run -q && cd ..
```
