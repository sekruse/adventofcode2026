//! Toy puzzle for `day00` — demonstrates the layout used for every day.
//!
//! Santa handed us a list of present counts, grouped one line at a time.
//!
//! - **Part 1** (initial riddle): how many presents are there in total?
//!   Sum every number in the input.
//! - **Part 2** (bonus riddle): which group is the heaviest?
//!   Return the largest sum of the numbers on a single line.
//!
//! Both parts read the *same* input; the bonus riddle is just a closely
//! related variation of the initial one.
//!
//! Example input:
//!
//! ```text
//! 1 2 3
//! 4 5
//!
//! 6 7 8
//! ```
//!
//! Part 1 answers `36` (the sum of all numbers), part 2 answers `21`
//! (the heaviest line). The unit tests below pin that example.

/// Part 1: sum of all numbers in the input.
pub fn part1(input: &str) -> u64 {
    input.split_whitespace().filter_map(number).sum()
}

/// Part 2: largest sum of the numbers on a single line.
pub fn part2(input: &str) -> u64 {
    input
        .lines()
        .map(|line| line.split_whitespace().filter_map(number).sum::<u64>())
        .max()
        .unwrap_or(0)
}

/// Parse one whitespace-separated token as a number.
fn number(token: &str) -> Option<u64> {
    token.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example input and outputs from the puzzle statement.
    const EXAMPLE: &str = "1 2 3\n4 5\n\n6 7 8\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 36);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 21);
    }
}
