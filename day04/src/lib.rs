pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

/// Part 1: iterate point pairs on the same row, check if they span a square
pub fn part1(input: &str) -> Result<u64> {
    let mut result = 0;
    for line in input.lines() {
        // Load positions of characters.
        //let mut positions = HashMap::new();
        let mut positions = Vec::new();
        for (i, ch) in line.chars().enumerate() {
            match Color::parse(ch) {
                Ok(Some(color)) => positions.push((i, color)),
                Err(msg) => return Err(std::borrow::Cow::from(format!("in {line}: {msg}"))),
                _ => (),
            }
        }
        let mut len = 1;
        'len_loop: loop {
            let mut code: Vec<Option<Color>> = Vec::from_fn(len, |_| None);
            for (i, color) in &positions {
                let effective_pos = i % len;
                if let Some(Some(existing_color)) = code.get(effective_pos)
                    && existing_color != color
                {
                    len += 1;
                    continue 'len_loop;
                }
                code[effective_pos] = Some(color.clone())
            }
            break;
        }
        result += len
    }
    Ok(result as u64)
}

/// Part 2: rearrange the instructions for maximum distance
pub fn part2(input: &str) -> Result<u64> {
    let lines: Vec<&str> = input.lines().collect();
    let big_code = lines.join("");
    part1(&big_code)
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn parse(ch: char) -> Result<Option<Self>> {
        match ch {
            'r' => Ok(Some(Color::Red)),
            'o' => Ok(Some(Color::Orange)),
            'y' => Ok(Some(Color::Yellow)),
            'g' => Ok(Some(Color::Green)),
            'b' => Ok(Some(Color::Blue)),
            'v' => Ok(Some(Color::Violet)),
            '?' => Ok(None),
            _ => Err(std::borrow::Cow::from(format!("unknown color: '{}'", ch))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_all_examples() {
        assert_eq!(part1(include_str!("example1.txt")), Ok(16))
    }

    #[test]
    fn part2_all_examples() {
        assert_eq!(part2(include_str!("example2.txt")), Ok(16))
    }
}
