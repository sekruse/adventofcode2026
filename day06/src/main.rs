//! Command-line interface for day 06.
//!
//! Runs the requested part(s) of the toy puzzle on a puzzle input file and
//! writes the result(s) to stdout.
//!
//! Usage: `day06 [1 | 2 | all] [-i PATH]`
//!
//! - Part: `1`, `2`, or `all` (default: `all`).
//! - `-i PATH` / `--input PATH`: the input file to read (default:
//!   `input.txt` in the day's directory, next to `Cargo.toml`).

use day06::{self, Result as DayResult};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Which riddle(s) to run.
enum Part {
    One,
    Two,
    All,
}

/// The parsed command line.
struct Cli {
    part: Part,
    input: PathBuf,
}

impl Cli {
    /// Parse the process arguments; the part and the flag may appear in
    /// any order.
    fn from_args() -> Result<Cli, String> {
        let mut cli = Cli {
            part: Part::All,
            input: default_input_path(),
        };

        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-i" | "--input" => {
                    let path = args
                        .next()
                        .ok_or_else(|| "-i/--input requires a PATH argument".to_string())?;
                    cli.input = PathBuf::from(path);
                }
                "1" => cli.part = Part::One,
                "2" => cli.part = Part::Two,
                "all" => cli.part = Part::All,
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        Ok(cli)
    }
}

/// Print the part's error to stderr, or return its value.
fn resolve<T>(part: &str, result: DayResult<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(message) => {
            eprintln!("error: part {part}: {message}");
            None
        }
    }
}

fn main() -> ExitCode {
    let cli = match Cli::from_args() {
        Ok(cli) => cli,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("usage: day06 [1 | 2 | all] [-i PATH]");
            return ExitCode::from(2);
        }
    };

    let input = match fs::read_to_string(&cli.input) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("error: could not read input file {:?}: {err}", cli.input);
            return ExitCode::FAILURE;
        }
    };

    match cli.part {
        Part::One => {
            let Some(value) = resolve("1", day06::part1(&input)) else {
                return ExitCode::FAILURE;
            };
            println!("{value}");
        }
        Part::Two => {
            let Some(value) = resolve("2", day06::part2(&input)) else {
                return ExitCode::FAILURE;
            };
            println!("{},{}", value.0, value.1);
        }
        Part::All => {
            let one = resolve("1", day06::part1(&input));
            let two = resolve("2", day06::part2(&input));
            let (Some(one), Some(two)) = (one, two) else {
                return ExitCode::FAILURE;
            };
            println!("part 1: {one}");
            println!("part 2: {},{}", two.0, two.1);
        }
    }
    ExitCode::SUCCESS
}

/// The default input file: `input.txt` in the day's directory, next to
/// `Cargo.toml`. Override it with `-i PATH`.
fn default_input_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt")
}
