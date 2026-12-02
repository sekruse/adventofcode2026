use std::collections::HashMap;

const ORDER: &str = "roygbv";

/// Part 1: simulate the robot's moves, calculate travelled distance
pub fn part1(input: &str) -> Result<u64, String> {
    let mut pos: u64 =
        ORDER.find('r').ok_or("expected 'r' to have an index".to_string())? as u64;
    let mut res: u64 = 0;
    for ch in input.chars() {
        if let Some(next_pos) = ORDER.find(ch) {
            let next_pos = next_pos as u64;
            if next_pos > pos {
                res += next_pos - pos;
            } else {
                res += next_pos + ORDER.len() as u64 - pos;
            }
            pos = next_pos;
        }
    }
    Ok(res)
}

/// Part 2: rearrange the instructions for maximum distance
pub fn part2(input: &str) -> Result<u64, String> {
    // We don't need to actually figure out the order but instead just do some math.
    let pos_count: HashMap<u64, u64> = input.chars()
        .filter_map(|ch| ORDER.find(ch))
        .fold(HashMap::new(), |mut map, pos| {
            let v = map.entry(pos as u64).or_insert(0);
            *v += 1;
            map
        });
    // First, every character that repeats n times adds n-1 times the maximal distance, wrapping
    // around completely.
    let repetition_dist = ORDER.len() as u64 * pos_count.values().fold(0, |sum, count| sum + count - 1);
    // With repeating characters out of the way, we can then focus on the distinct characters.
    // We order them in a descending fashion (except that "r" comes first). For k distinct
    // characters, we wrap around k-1 times. And then add the remainder distance for the last
    // character.
    let remainder = pos_count.keys()
        .map(|pos| match pos { 0 => ORDER.len() as u64, p => *p })
        .min().unwrap_or(0);
    let switch_dist = ORDER.len() as u64 * (pos_count.len() - 1) as u64 + remainder;
    Ok(repetition_dist + switch_dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), Ok(16));
        assert_eq!(part1("roygbv"), Ok(11));
        assert_eq!(part1("vbgyor"), Ok(30));
        assert_eq!(part1("vvvvvv"), Ok(35));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("vrvbvg"), Ok(33));
        assert_eq!(part2("groovyyoyo"), Ok(55));
        assert_eq!(part2("roygbvroygbvroygbv"), Ok(103));
    }
}
