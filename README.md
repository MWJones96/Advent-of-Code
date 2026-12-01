# Advent of Code in Rust

Solutions to the [Advent of Code](https://adventofcode.com/) puzzles, written in Rust and run from a single command-line binary. Each year is a module, so new events slot in alongside the old ones.

## Overview

Each puzzle day lives in its own module with `part1` and `part2` functions that take the puzzle input as a string and return the answer as a string, so any input can be passed in, including the examples in the tests. Each day's entry point embeds its `input.txt` at compile time with `include_str!` and hands it to the shared `run` function in `src/main.rs`, which prints `Part 1: <answer>` and `Part 2: <answer>`.

Years currently in the crate: 2024, 2025 and 2026, the last scaffolded and ready for December.

## What's implemented

| Event | Days | Notes |
| --- | --- | --- |
| 2025 | 1 to 11 | Both parts solved. |
| 2025 | 12 | Part 1 only. It prints a lower and upper bound on the answer, from area checks, rather than packing the shapes exactly. |
| 2024 | 1 to 20 | Both parts solved. |
| 2024 | 21 to 25 | Stubs that return "not implemented yet". |
| 2026 | 1 to 12 | Stubs ready for the 2026 event. |

Some solutions use external crates: Z3 (through the `z3` crate) solves the integer systems in 2024 day 13 and 2025 day 10, and `ordered-float` is used in 2025 day 8.

## Tech stack

- Rust, 2024 edition
- [`regex`](https://crates.io/crates/regex) for input parsing
- [`z3`](https://crates.io/crates/z3) bindings to the Z3 SMT solver
- [`ordered-float`](https://crates.io/crates/ordered-float) and [`once_cell`](https://crates.io/crates/once_cell)

## Getting started

### Prerequisites

- A Rust toolchain that supports the 2024 edition (Rust 1.85 or later)
- The Z3 library and headers, plus Clang, for the `z3` crate to build and link against (for example `brew install z3` on macOS or `apt install libz3-dev clang` on Debian and Ubuntu)
- Your own puzzle input for each day, saved as `input.txt` in that day's directory (for example `src/aoc2025/day7/input.txt`). Because inputs are embedded at compile time, the build fails if one is missing.

### Build

```sh
cargo build --release
```

## Usage

```sh
cargo run --release -- <year>          # run every day of a year
cargo run --release -- <year> <day>    # run one day
cargo run --release -- all             # run every day of every year
```

Examples:

```sh
cargo run --release -- 2025       # all 2025 days
cargo run --release -- 2025 7     # 2025 day 7
cargo run --release -- 2024 15    # 2024 day 15
```

Running with no arguments prints the usage text.

## Tests

Solved days have unit tests in `dayN.rs` that check each part against the examples from the puzzle text, held inline as string constants. Where the example uses a different parameter from the real puzzle (a smaller grid, fewer steps), the logic sits in a helper that takes the parameter, and `part1`/`part2` call it with the real value.

```sh
cargo test                   # everything
cargo test aoc2024::day14    # one day
```

## Project structure

```
src/
├── main.rs            # argument parsing, the shared run function; YEARS lists each year's run_day / run_all
├── aoc2024/
│   ├── mod.rs         # run_day / run_all for 2024 (days 1-25)
│   └── dayN/
│       ├── dayN.rs    # part1, part2, the dayN entry point and example tests
│       └── input.txt  # puzzle input, embedded at compile time
├── aoc2025/           # days 1-12, same layout
└── aoc2026/           # days 1-12, same layout
```

## Adding a year

1. Copy the layout of an existing year to `src/aocYYYY/`, with a `mod.rs` exposing `run_day` and `run_all`.
2. Add `mod aocYYYY;` and an entry in `YEARS` in `src/main.rs`.

Advent of Code has 12 puzzles a year from 2025 onwards, so `aoc2026` has days 1 to 12. Each 2026 day has an empty `input.txt` so the crate builds; paste in your input on the day.

## Status and limitations

- 2024 days 21 to 25 and all of 2026 are placeholders.
- 2025 day 12 reports a range rather than a single answer, and has no part 2.
- `Cargo.toml` declares `clipboard` and `sound` features, but no code uses them yet.

## Acknowledgements

Puzzles by Eric Wastl at [Advent of Code](https://adventofcode.com/).
