# Advent of Code 2026

My solutions for the [Advent of Code](https://adventofcode.com/2026) 2026 event, written in Rust.

## Layout

Each day is its own small cargo package inside the workspace:

```
.
├── Cargo.toml        # workspace root — members: `day*`
├── README.md
├── .gitignore
└── day00/            # example day with a toy puzzle
    ├── Cargo.toml    # package `day00`
    ├── input.txt     # puzzle input, shared by both riddles
    └── src/
        ├── lib.rs    # part1()/part2() + unit tests for the puzzle's examples
        └── main.rs   # CLI: reads the input file, writes the answer(s) to stdout
```

## Conventions

- **One package per day**, named `dayNN` in its own directory `dayNN/`.
  The workspace glob `members = ["day*"]` picks new packages up
  automatically — nothing to register.
- **One input file per day.** `dayNN/input.txt` is the input for *both*
  riddles: every day has an initial riddle (part 1) and a closely related
  bonus riddle (part 2), and they operate on the same input.
- **Pure solvers in `src/lib.rs`.** `part1(input: &str)` and
  `part2(input: &str)` contain the whole solution and return the answer
  (typically a number, but any type that can be printed works). Keeping
  them pure — no file I/O — is what makes the examples testable.
- **Thin CLI in `src/main.rs`.** The binary only reads the input file,
  calls the solver(s) for the requested part, and prints the result to
  stdout. The input comes from `-i PATH` / `--input PATH` (any position on
  the command line); when omitted, it falls back to `input.txt` next to the
  day's `Cargo.toml` (via `CARGO_MANIFEST_DIR`, so it works from any working
  directory).
- **Examples are tests.** The example inputs and outputs from the puzzle
  statement live in `#[test]`s in `src/lib.rs`, so a wrong solution is
  caught before it is ever run against the real input.

## Running

```sh
cargo run -p day00                    # both parts, labeled
cargo run -p day00 -- 1               # part 1 only, bare number
cargo run -p day00 -- 2               # part 2 only, bare number
cargo run -p day00 -- all             # explicit "both parts"
cargo run -p day00 -- -i PATH         # read a different input file
cargo run -p day00 -- 2 -i PATH       # flag and part can appear in any order
```

## Testing

```sh
cargo test                # all days
cargo test -p day00       # a single day
```

## Bootstrapping a new day

1. Copy the example day:

   ```sh
   cp -r day00 day01
   ```

2. Rename the package in `day01/Cargo.toml` (`name = "day01"`).
3. Put the puzzle input into `day01/input.txt`.
4. Replace `part1`/`part2` in `day01/src/lib.rs` with the real logic, and
   update the `EXAMPLE` tests with the example input and outputs from the
   puzzle statement (one test per riddle).
5. Verify:

   ```sh
   cargo test -p day01 && cargo run -p day01
   ```

The new directory is picked up by the workspace automatically because of
`members = ["day*"]` — no changes to the root `Cargo.toml` needed.

## Progress

| Day | Part 1 | Part 2 |
| --- | :----: | :----: |
| 00 (example) | ✅ | ✅ |
