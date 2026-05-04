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

The solver uses depth-first search with a shrinking list. It starts with a list of four numbers. At each step it picks every possible pair from the list, removes that pair, applies each valid operation (+, −, ×, ÷), and pushes the result back — producing a list one element shorter. It recurses on that smaller list until only one element remains; if it equals 24, a solution is found. Subtraction is only applied when the result is non-negative; division only when the result is exact (no fractions). Because all pairs and all operations are tried before backtracking, the search is exhaustive and returns the first solution found.
