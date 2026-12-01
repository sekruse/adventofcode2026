//! Command-line interface for day 00.
//!
//! Runs the requested part(s) of the toy puzzle on a puzzle input file and
//! writes the result(s) to stdout.
//!
//! Usage: `day00 [1 | 2 | all] [-i PATH]`
//!
//! - Part: `1`, `2`, or `all` (default: `all`).
//! - `-i PATH` / `--input PATH`: the input file to read (default:
//!   `input.txt` in the day's directory, next to `Cargo.toml`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Which riddle(s) to run.
#[derive(Default)]
enum Part {
    One,
    Two,
    #[default]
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
            part: Part::default(),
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
                other => return Err(format!("unknown argument: {other:?}")),
            }
        }
        Ok(cli)
    }
}

fn main() -> ExitCode {
    let cli = match Cli::from_args() {
        Ok(cli) => cli,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("usage: day00 [1 | 2 | all] [-i PATH]");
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
        Part::One => println!("{}", day00::part1(&input)),
        Part::Two => println!("{}", day00::part2(&input)),
        Part::All => {
            println!("part 1: {}", day00::part1(&input));
            println!("part 2: {}", day00::part2(&input));
        }
    }
    ExitCode::SUCCESS
}

/// The default input file: `input.txt` in the day's directory, next to
/// `Cargo.toml`. Override it with `-i PATH`.
fn default_input_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt")
}
