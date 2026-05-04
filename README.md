# The 24 Game Solver

A command-line solver for the [24 game](https://en.wikipedia.org/wiki/24_(puzzle)). Given four numbers (card values 1–13), it finds a mathematical expression using +, −, ×, and ÷ that evaluates to 24.

## Usage

```
cargo run -- <n1> <n2> <n3> <n4>
```

Each number must be between 1 and 13 (inclusive).

**Example:**

```
$ cargo run -- 3 8 3 8
(8 / (3 - 8/3))
```

```
$ cargo run -- 1 2 3 4
((1 + 2 + 3) * 4)
```

If no solution exists, the program reports that.

## Build

```
cargo build --release
./target/release/the-24-game-solver 3 8 3 8
```

## How it works

The solver performs an exhaustive recursive search over all ways to combine the four numbers pairwise using +, −, ×, and ÷. At each step it picks a pair, applies an operation, and recurses on the resulting three numbers. Integer-only arithmetic is enforced: subtraction only when the result is non-negative, division only when the result is exact.
