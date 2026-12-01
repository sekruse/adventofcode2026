use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Part 1: find the three most common integers
pub fn part1(input: &str) -> Result<u64, &str> {
    let counter = count_numbers(input, 3)?;
    let mut heap: BinaryHeap<(u64, u64)> = counter
        .into_iter()
        .map(|(n, count)| (count, n))
        .collect();
    let first = heap.pop().unwrap().1;
    let second = heap.pop().unwrap().1;
    let third = heap.pop().unwrap().1;
    Ok(first * second * third)
}

/// Part 2: find the three least common integers
pub fn part2(input: &str) -> Result<u64, &str> {
    let counter = count_numbers(input, 3)?;
    let mut heap: BinaryHeap<(Reverse<u64>, u64)> = counter
        .into_iter()
        .map(|(n, count)| (Reverse(count), n))
        .collect();
    let first = heap.pop().unwrap().1;
    let second = heap.pop().unwrap().1;
    let third = heap.pop().unwrap().1;
    Ok(first * second * third)
}

/// Count how often each number appears in the input, one number per line.
/// Errors if fewer than `min` distinct numbers appear.
fn count_numbers(input: &str, min: usize) -> Result<HashMap<u64, u64>, &str> {
    let counter = input
        .lines()
        .filter_map(|line| line.parse().ok())
        .fold(HashMap::new(), |mut map, n: u64| {
            let v = map.entry(n).or_insert(0);
            *v += 1;
            map
        });
    if counter.len() < min {
        Err("not enough different elements")
    } else {
        Ok(counter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example input from the puzzle statement, inlined at compile time
    /// from `example.txt` (path relative to this file).
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), Ok(186276));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), Ok(193050));
    }
}
