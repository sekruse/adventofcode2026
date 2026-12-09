use std::{borrow::Cow, fmt::Write};

pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

const LEFT: (isize, isize) = (-1, 0);
const RIGHT: (isize, isize) = (1, 0);
const UP: (isize, isize) = (0, -1);
const DOWN: (isize, isize) = (0, 1);

/// Part 1: traverse the state graph with (button presses, number) as nodes
pub fn part1(input: &str) -> Result<usize> {
    let mut pcb = PCB::parse(input)?;
    println!("{}", &pcb);
    loop {
        let mut changes: usize = 0;
        for x in 0..pcb.width {
            for y in 0..pcb.height {
                if pcb.get(x, y).unwrap() != &Tile::Empty {
                    continue;
                }
                let mut possible_connections: Vec<(isize, isize)> = Vec::new();
                let mut safe_connections: Vec<(isize, isize)> = Vec::new();
                for dir in vec![LEFT, RIGHT, UP, DOWN] {
                    let b = pcb.get_boundary(x, y, dir);
                    match pcb.get_boundary(x, y, dir) {
                        Boundary::Unknown => possible_connections.push(dir),
                        Boundary::Connection => {
                            possible_connections.push(dir);
                            safe_connections.push(dir);
                        }
                        _ => {}
                    }
                }
                let new_tile = if safe_connections.len() == 2 {
                    Tile::from_connection_dirs(safe_connections)
                } else if possible_connections.len() == 2 {
                    Tile::from_connection_dirs(possible_connections)
                } else {
                    None
                };
                if let Some(t) = new_tile {
                    pcb.set(x, y, t);
                    changes += 1;
                }
            }
        }
        if changes == 0 {
            break;
        }
    }
    println!("{}", &pcb);
    Ok(pcb.print_time_micros())
}

/// Part 2: traverse the state graph with (number) as nodes
pub fn part2(_input: &str) -> Result<i32> {
    Err(Cow::from("TODO"))
}

#[derive(PartialEq, Eq, Debug)]
enum Boundary {
    Unknown,
    Connection,
    Blocked,
}

#[derive(PartialEq, Eq)]
pub enum Tile {
    Empty,
    Obstruction,
    Horizontal,
    Vertical,
    LeftUp,
    LeftDown,
    RightUp,
    RightDown,
}

impl Tile {
    pub fn as_str(&self) -> &str {
        match self {
            Tile::Empty => "·",
            Tile::Obstruction => "█",
            Tile::Horizontal => "─",
            Tile::Vertical => "│",
            Tile::LeftUp => "┘",
            Tile::LeftDown => "┐",
            Tile::RightUp => "└",
            Tile::RightDown => "┌",
        }
    }
    pub fn parse(ch: char) -> Result<Tile> {
        match ch {
            '.' => Ok(Tile::Empty),
            '#' => Ok(Tile::Obstruction),
            '-' => Ok(Tile::Horizontal),
            '|' => Ok(Tile::Vertical),
            'J' => Ok(Tile::LeftUp),
            '7' => Ok(Tile::LeftDown),
            'L' => Ok(Tile::RightUp),
            'F' => Ok(Tile::RightDown),
            _ => Err(Cow::from(format!("unknown char: {}", ch))),
        }
    }
    fn from_connection_dirs(dirs: Vec<(isize, isize)>) -> Option<Self> {
        if dirs == vec![LEFT, RIGHT] {
            Some(Tile::Horizontal)
        } else if dirs == vec![UP, DOWN] {
            Some(Tile::Vertical)
        } else if dirs == vec![LEFT, UP] {
            Some(Tile::LeftUp)
        } else if dirs == vec![LEFT, DOWN] {
            Some(Tile::LeftDown)
        } else if dirs == vec![RIGHT, UP] {
            Some(Tile::RightUp)
        } else if dirs == vec![RIGHT, DOWN] {
            Some(Tile::RightDown)
        } else {
            panic!();
            None
        }
    }
    fn boundary(&self, dir: (isize, isize)) -> Boundary {
        match self {
            Tile::Empty => Boundary::Unknown,
            Tile::Obstruction => Boundary::Blocked,
            Tile::Horizontal => {
                if dir == LEFT || dir == RIGHT {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
            Tile::Vertical => {
                if dir == UP || dir == DOWN {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
            Tile::LeftUp => {
                if dir == LEFT || dir == UP {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
            Tile::LeftDown => {
                if dir == LEFT || dir == DOWN {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
            Tile::RightUp => {
                if dir == UP || dir == RIGHT {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
            Tile::RightDown => {
                if dir == DOWN || dir == RIGHT {
                    Boundary::Connection
                } else {
                    Boundary::Blocked
                }
            }
        }
    }
    pub fn print_time_micros(&self) -> Option<usize> {
        match self {
            Tile::Vertical => Some(2),
            Tile::Horizontal => Some(3),
            Tile::RightDown => Some(5),
            Tile::LeftDown => Some(7),
            Tile::RightUp => Some(11),
            Tile::LeftUp => Some(13),
            _ => None,
        }
    }
}

pub struct PCB {
    width: usize,
    height: usize,
    tiles: Vec<Vec<Tile>>,
}

impl PCB {
    fn parse(input: &str) -> Result<PCB> {
        let mut width: usize = 0;
        let mut tiles: Vec<Vec<Tile>> = Vec::new();
        for line in input.lines() {
            let mut row = Vec::new();
            for ch in line.chars() {
                row.push(Tile::parse(ch)?);
            }
            if let Some(row0) = tiles.get(0)
                && row0.len() != row.len()
            {
                return Err(Cow::from("inconsistent row lengths"));
            }
            tiles.push(row);
        }
        Ok(PCB {
            height: tiles.len(),
            width: tiles.get(0).map(|r| r.len()).unwrap_or_default(),
            tiles,
        })
    }

    fn get(&self, x: usize, y: usize) -> Option<&Tile> {
        self.tiles.get(y).map(|row| row.get(x)).flatten()
    }

    fn get_boundary(&self, x: usize, y: usize, dir: (isize, isize)) -> Boundary {
        let x2 = x as isize + dir.0;
        let y2 = y as isize + dir.1;
        if x2 < 0 || x2 >= self.width as isize || y2 < 0 || y2 >= self.height as isize {
            return Boundary::Blocked;
        }
        self.get(x2 as usize, y2 as usize)
            .unwrap()
            .boundary((-dir.0, -dir.1))
    }

    fn set(&mut self, x: usize, y: usize, tile: Tile) {
        let mut row = self.tiles.get_mut(y).unwrap();
        let mut entry = row.get_mut(x).unwrap();
        *entry = tile;
    }

    fn print_time_micros(&self) -> usize {
        let mut time: usize = 0;
        for (r, row) in self.tiles.iter().enumerate() {
            for (c, tile) in row.iter().enumerate() {
                time += tile.print_time_micros().unwrap_or_default() * (1 + r + 1000 * c)
            }
        }
        time
    }
}

impl std::fmt::Display for PCB {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char('╔');
        for i in 0..self.width {
            f.write_char('═');
        }
        f.write_char('╗');
        f.write_char('\n');
        for row in &self.tiles {
            f.write_char('║');
            for tile in row {
                f.write_str(tile.as_str());
            }
            f.write_char('║');
            f.write_char('\n');
        }
        f.write_char('╚');
        for i in 0..self.width {
            f.write_char('═');
        }
        f.write_char('╝');
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        assert_eq!(
            part1(include_str!("example-part1-input1.txt")),
            part1(include_str!("example-part1-output1.txt"))
        )
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(include_str!("example-part1-input2.txt")), Ok(1853455))
    }

    #[test]
    fn part2_all_examples() {
        // TODO
    }
}
