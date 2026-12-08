use regex::Regex;
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

/// Part 1: traverse the state graph with (button presses, number) as nodes
pub fn part1(input: &str) -> Result<Point> {
    let mut operations: HashMap<String, Operation> = HashMap::new();
    for line in input.lines() {
        let (identifier, op) = Operation::parse(line)?;
        operations.insert(identifier.to_string(), op);
    }
    let mut cache: HashMap<String, Point> = HashMap::new();
    let root_op = operations.get("SHOVEL").ok_or("no shovel")?;
    Ok(root_op.apply("SHOVEL", &operations, &mut cache))
}

/// Part 2: traverse the state graph with (number) as nodes
pub fn part2(input: &str) -> Result<Point> {
    let mut operations: HashMap<String, Operation> = HashMap::new();
    for line in input.lines() {
        let (identifier, op) = Operation::parse(line)?;
        operations.insert(identifier.to_string(), op);
    }
    let mut new_ops: Vec<(String, Operation)> = Vec::new();
    for (identifier, op) in operations.iter() {
        let variants = op.get_variants(identifier);
        for (id2, op2) in variants {
            if !operations.contains_key(id2) {
                new_ops.push((id2.to_string(), op2));
            }
        }
    }
    for (identifier, op) in new_ops {
        operations.insert(identifier, op);
    }
    let mut cache: HashMap<String, Point> = HashMap::new();
    let root_op = operations.get("X").ok_or("no shovel")?;
    Ok(root_op.apply("X", &operations, &mut cache))
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

impl std::ops::Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self::Output {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl std::ops::Neg for Point {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::Output {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl std::ops::Div<i32> for Point {
    type Output = Self;
    fn div(self, scalar: i32) -> Self::Output {
        Self::Output {
            x: self.x / scalar,
            y: self.y / scalar,
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Operation {
    Constant(Point),
    Offset { base: String, delta: Point },
    Midpoint { base1: String, base2: String },
    Extend { base: String, mid: String },
}

static POS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap());
static OFFSET_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap());
static MIDPOINT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

impl Operation {
    fn parse(s: &str) -> Result<(&str, Self)> {
        if let Some(cap) = POS_RE.captures(s) {
            let result: &str = cap.get(1).unwrap().as_str();
            let x: i32 = cap
                .get(2)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse new digit: {e}"))?;
            let y: i32 = cap
                .get(3)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse new digit: {e}"))?;
            return Ok((result, Operation::Constant(Point { x, y })));
        }
        if let Some(cap) = OFFSET_RE.captures(s) {
            let result: &str = cap.get(1).unwrap().as_str();
            let x: i32 = cap
                .get(2)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse new digit: {e}"))?;
            let y: i32 = cap
                .get(3)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|e| format!("parse new digit: {e}"))?;
            let base: &str = cap.get(4).unwrap().as_str();
            return Ok((
                result,
                Operation::Offset {
                    base: base.to_owned(),
                    delta: Point { x, y },
                },
            ));
        }
        if let Some(cap) = MIDPOINT_RE.captures(s) {
            let result: &str = cap.get(1).unwrap().as_str();
            let base1: &str = cap.get(2).unwrap().as_str();
            let base2: &str = cap.get(3).unwrap().as_str();
            return Ok((
                result,
                Operation::Midpoint {
                    base1: base1.to_owned(),
                    base2: base2.to_owned(),
                },
            ));
        }
        Err(Cow::from(format!("illegal spec: \"{}\"", s)))
    }

    fn apply(
        &self,
        identifier: &str,
        operations: &HashMap<String, Operation>,
        cache: &mut HashMap<String, Point>,
    ) -> Point {
        println!("Calculating {}", identifier);
        if let Some(val) = cache.get(identifier) {
            return val.clone();
        }
        let val = match self {
            Operation::Constant(p) => p.clone(),
            Operation::Offset { base, delta } => {
                let op = operations
                    .get(base)
                    .expect(format!("expected operation {}", base).as_str());
                op.apply(base, operations, cache)
            }
            Operation::Midpoint { base1, base2 } => {
                let val1 = {
                    let op = operations.get(base1).unwrap();
                    op.apply(base1, operations, cache)
                };
                let val2 = {
                    let op = operations.get(base2).unwrap();
                    op.apply(base2, operations, cache)
                };
                (val1 + val2) / 2
            }
            Operation::Extend { base, mid } => {
                let base_val = {
                    let op = operations.get(base).unwrap();
                    op.apply(base, operations, cache)
                };
                let mid_val = {
                    let op = operations.get(mid).unwrap();
                    op.apply(mid, operations, cache)
                };
                mid_val.clone() + -base_val + mid_val
            }
        };
        cache.insert(identifier.to_owned(), val.clone());
        val
    }

    fn get_variants(&self, identifier: &str) -> Vec<(&str, Operation)> {
        match self {
            Operation::Offset { base, delta } => vec![(
                base,
                Operation::Offset {
                    base: identifier.to_string(),
                    delta: -(delta.clone()),
                },
            )],
            Operation::Midpoint { base1, base2 } => vec![
                (
                    base1,
                    Operation::Extend {
                        base: base2.to_owned(),
                        mid: identifier.to_string(),
                    },
                ),
                (
                    base2,
                    Operation::Extend {
                        base: base1.to_owned(),
                        mid: identifier.to_string(),
                    },
                ),
            ],
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_all_examples() {
        assert_eq!(
            part1(include_str!("example-part1.txt")),
            Ok(Point { x: 10185, y: 13797 })
        )
    }

    #[test]
    fn part2_all_examples() {
        // TOOD
    }
}
