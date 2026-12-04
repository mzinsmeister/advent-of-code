# Advent of Code 2026

Day 1 is ready in `src/bin/day01.rs`. Paste the example from the puzzle into
`input/day01_demo.txt` and save your personal input as `input/day01.txt`.
Git ignores personal inputs and tracks examples.

```sh
./aoc demo 1                 # run both parts on the example
./aoc run 1                  # run both parts on your input
./aoc run 1 --release        # run both parts with an optimized build
./aoc run 1 --release --time # time each part with an optimized build
./aoc test 1                 # run this day's tests
./aoc new 2                  # create the next solver and its example file
```

`--time` works with `run` and `demo`. It reports each part's solve time on
stderr after reading the input.

Implement `part1` and `part2` in the day's source file. Each receives the
input exactly as saved. Use `input.lines()` for line-based puzzles and choose
the return type for each answer. Set the expected answers in the example
tests and remove each `#[ignore]` as you solve that part.

The helper uses Bash and Cargo. You can also use Cargo directly to try a
custom input or run every day's tests.

```sh
cargo run --bin day01 < my-example.txt
cargo test
```
