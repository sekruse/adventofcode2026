use std::borrow::Cow;

pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

/// Part 1: traverse the state graph with (button presses, number) as nodes
pub fn part1(input: &str) -> Result<String> {
    let settings = Input::parse(input)?;
    let mut buf = settings.seed.to_string();
    for round in 1.. {
        if buf.len() >= settings.start - 1 + settings.length {
            break;
        }
        let copy = buf.get((round - 1)..(2 * round - 1)).unwrap();
        buf.push_str(copy.chars().rev().collect::<String>().as_str());
    }
    Ok(buf[settings.start-1..settings.start - 1 + settings.length].to_string())
}

/// Part 2: traverse the state graph with (number) as nodes
pub fn part2(_input: &str) -> Result<String> {
    // Idea: Trace backwards for each position that we need in the password: Where does it come
    // from? Repeat until we have mapped it down to a position in the seed.
    Err(Cow::from("TODO"))
}

/// Calculate the original position of the pos in the seed.
fn calculate_src_pos(_seed_len: usize, _pos: usize) -> Option<usize> {
    unimplemented!()
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn parse(spec: &str) -> Result<Input> {
        let lines: Vec<&str> = spec.lines().collect();
        if lines.len() != 3 {
            return Err(Cow::from("expected 3 lines"));
        }
        let seed = lines
            .get(0)
            .unwrap()
            .strip_prefix("Seed: ")
            .ok_or("expected seed")?;
        let start = lines
            .get(1)
            .unwrap()
            .strip_prefix("Password start: ")
            .ok_or("expected start")?;
        let length = lines
            .get(2)
            .unwrap()
            .strip_prefix("Password length: ")
            .ok_or("expected length")?;

        Ok(Input {
            seed: seed.to_string(),
            start: start.parse::<usize>().map_err(|err| err.to_string())?,
            length: length.parse::<usize>().map_err(|err| err.to_string())?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_all_examples() {
        assert_eq!(
            part1(include_str!("example-part1.txt")),
            Ok("dceacbed".to_string())
        );
    }

    #[test]
    fn part2_all_examples() {
        // TODO
    }
}
