use regex::Regex;
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;

pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

/// Part 1: traverse the state graph with (button presses, number) as nodes
pub fn part1(input: &str) -> Result<u64> {
    const MAX_PRESSES: u8 = 3;
    let buttons = Button::parse_all(input)?;
    let mut seen_nodes: HashSet<(u8, u64)> = HashSet::new();
    let mut seen_numbers: HashSet<u64> = HashSet::new();
    let mut next_nodes: Vec<(u8, u64)> = Vec::new();
    next_nodes.push((0, 0));
    while let Some((presses, number)) = next_nodes.pop() {
        for button in &buttons {
            let next_number = button.apply(number);
            let new_node = ((presses + 1, next_number));
            if seen_nodes.insert(new_node) {
                if presses + 1 < MAX_PRESSES {
                    next_nodes.push(new_node);
                }
                seen_numbers.insert(next_number);
            }
        }
    }
    Ok(seen_numbers.iter().sum())
}

/// Part 2: traverse the state graph with (number) as nodes
pub fn part2(input: &str) -> Result<u64> {
    const MAX_NUMBER: u64 = 9999;
    let buttons = Button::parse_all(input)?;
    let mut seen_numbers: HashSet<u64> = HashSet::new();
    let mut next_numbers: Vec<u64> = Vec::new();
    next_numbers.push(0);
    while let Some(number) = next_numbers.pop() {
        for button in &buttons {
            let next_number = button.apply(number);
            if next_number > MAX_NUMBER {
                continue;
            }
            if seen_numbers.insert(next_number) {
                next_numbers.push(next_number);
            }
        }
    }
    Ok(seen_numbers.iter().sum())
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { old: u8, new: u8 },
    Octalize,
    Delete,
}

static APPEND_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)\]").unwrap());
static MULTIPLY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*(\d)\]").unwrap());
static DIVIDE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[/(\d)\]").unwrap());
static REPLACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)->(\d)\]").unwrap());
static OCTALIZE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[oct\]").unwrap());
static DELETE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[bksp\]").unwrap());

impl Button {
    fn parse(s: &str) -> Result<Self> {
        if let Some(cap) = REPLACE_RE.captures(s) {
            let old: u8 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse old digit: {e}"))?;
            let new: u8 = cap
                .get(2)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse new digit: {e}"))?;
            return Ok(Button::Replace { old, new });
        }
        if let Some(_) = OCTALIZE_RE.captures(s) {
            return Ok(Button::Octalize);
        }
        if let Some(_) = DELETE_RE.captures(s) {
            return Ok(Button::Delete);
        }
        if let Some(cap) = APPEND_RE.captures(s) {
            let n: u8 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse append digit: {e}"))?;
            return Ok(Button::Append(n));
        }
        if let Some(cap) = MULTIPLY_RE.captures(s) {
            let n: u8 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse multiply digit: {e}"))?;
            return Ok(Button::Multiply(n));
        }
        if let Some(cap) = DIVIDE_RE.captures(s) {
            let n: u8 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse divide digit: {e}"))?;
            return Ok(Button::Divide(n));
        }
        Err(Cow::from(format!("illegal spec: \"{}\"", s)))
    }

    fn parse_all(s: &str) -> Result<Vec<Self>> {
        s.split(' ').map(Button::parse).collect()
    }

    fn apply(&self, val: u64) -> u64 {
        match self {
            Button::Append(digit) => val * 10 + *digit as u64,
            Button::Delete => val / 10,
            Button::Multiply(digit) => val * *digit as u64,
            Button::Divide(digit) => val / *digit as u64,
            Button::Replace { old, new } => {
                let mut multiplier: u64 = 1;
                let mut res: u64 = 0;
                let mut residual = val;
                loop {
                    let mut r = residual % 10;
                    if r as u8 == *old {
                        r = *new as u64;
                    }
                    res += multiplier * r;
                    multiplier *= 10;
                    residual /= 10;
                    if residual == 0 {
                        break;
                    }
                }
                res
            }
            Button::Octalize => {
                let mut multiplier: u64 = 1;
                let mut res: u64 = 0;
                let mut residual = val;
                while residual > 0 {
                    let r = residual % 8;
                    res += multiplier * r;
                    multiplier *= 10;
                    residual /= 8;
                }
                res
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_parsing() {
        assert_eq!(Button::parse("[3]"), Ok(Button::Append(3)));
        assert_eq!(Button::parse("[*7]"), Ok(Button::Multiply(7)));
        assert_eq!(Button::parse("[/2]"), Ok(Button::Divide(2)));
        assert_eq!(
            Button::parse("[0->2]"),
            Ok(Button::Replace { old: 0, new: 2 })
        );
        assert_eq!(Button::parse("[oct]"), Ok(Button::Octalize));
        assert_eq!(Button::parse("[bksp]"), Ok(Button::Delete));
        // failure case
        assert!(Button::parse("[x]").is_err());

        assert_eq!(
            Button::parse_all("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            Ok(vec![
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace { old: 1, new: 9 },
                Button::Octalize,
                Button::Delete
            ])
        )
    }

    #[test]
    fn button_operations() {
        assert_eq!(Button::Append(4).apply(0), 4);
        assert_eq!(Button::Append(3).apply(2), 23);
        assert_eq!(Button::Replace { old: 3, new: 6 }.apply(3739), 6769);
        assert_eq!(Button::Octalize.apply(8), 10);
        assert_eq!(Button::Delete.apply(12345), 1234);
        assert_eq!(Button::Multiply(3).apply(7), 21);
        assert_eq!(Button::Divide(2).apply(10), 5);
        assert_eq!(Button::Replace { old: 0, new: 5 }.apply(0), 5);
        assert_eq!(Button::Octalize.apply(10), 12); // 10 in base 10 = 12 in base 8
    }

    #[test]
    fn part1_all_examples() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), Ok(4268))
    }

    #[test]
    fn part2_all_examples() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), Ok(35332647))
    }
}
