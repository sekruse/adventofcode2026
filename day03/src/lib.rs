use std::collections::HashSet;

pub use std::borrow::Cow;
pub type Result<T> = std::result::Result<T, Cow<'static, str>>;

/// Part 1: iterate point pairs on the same row, check if they span a square
pub fn part1(input: &str) -> Result<u64> {
    let map = Gridmap::parse(input)?;
    let mut square_count = 0;
    for (x1, y1) in &map {
        for (x2, y2) in &map {
            if y1 != y2 || x2 <= x1 {
                continue;
            }
            let square_width = x2 - x1;
            if y1 + square_width >= map.height {
                continue;
            }
            if !map.has_wall_at(&(x1, y1 + square_width))
                || !map.has_wall_at(&(x2, y1 + square_width))
            {
                continue;
            }
            square_count += 1;
        }
    }
    Ok(square_count)
}

/// Part 2: rearrange the instructions for maximum distance
pub fn part2(input: &str) -> Result<u64> {
    let map = Gridmap::parse(input)?;
    let mut square_count = 0;
    for (x1, y1) in &map {
        for (x2, y2) in &map {
            if y2 < y1 || x2 <= x1 {
                continue;
            }
            let (dx, dy) = (x2 - x1, y2 - y1);
            if y2 + dx >= map.height || dy > x1 {
                continue;
            }
            if !map.has_wall_at(&(x1 - dy, y1 + dx))
                || !map.has_wall_at(&(x2 - dy, y2 + dx))
            {
                continue;
            }
            square_count += 1;
        }
    }
    Ok(square_count)
}

/// Point2D is an alias for (x, y) tuples.
type Point2D = (usize, usize);

struct Gridmap {
    walls: HashSet<Point2D>,
    height: usize,
    width: usize,
}

impl Gridmap {
    fn parse(data: &str) -> Result<Gridmap> {
        let mut walls = HashSet::new();
        let mut width: Option<usize> = None;
        let mut y: usize = 0;
        for line in data.lines() {
            let row_width = line.chars().count();
            if row_width == 0 {
                continue;
            }
            if let Some(w) = width {
                if w != row_width {
                    return Err("mixed row lengths".into());
                }
            } else {
                width = Some(row_width);
            }
            for (x, ch) in line.chars().enumerate() {
                if ch == '#' {
                    walls.insert((x, y) as Point2D);
                } else if ch != '.' {
                    return Err(format!("illegal char: {}", ch).into());
                }
            }
            y += 1;
        }
        Ok(Gridmap {
            walls,
            height: y,
            width: width.unwrap_or(0),
        })
    }

    fn has_wall_at(&self, p: &Point2D) -> bool {
        self.walls.contains(p)
    }
}

impl<'a> IntoIterator for &'a Gridmap {
    type Item = Point2D;
    type IntoIter = GridmapIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        GridmapIter {
            inner: self.walls.iter(),
        }
    }
}

struct GridmapIter<'a> {
    inner: std::collections::hash_set::Iter<'a, Point2D>,
}

impl<'a> Iterator for GridmapIter<'a> {
    type Item = Point2D;
    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_grid() {
        let grid = Gridmap::parse("..#\n...\r\n").unwrap();
        assert_eq!(grid.width, 3);
        assert_eq!(grid.height, 2);
    }

    #[test]
    fn part1_all_examples() {
        let cases: [(&str, u64); 10] = [
            (include_str!("example1.txt"), 1),
            (include_str!("example2.txt"), 1),
            (include_str!("example3.txt"), 1),
            (include_str!("example4.txt"), 1),
            (include_str!("example5.txt"), 2),
            (include_str!("example6.txt"), 2),
            (include_str!("example7.txt"), 2),
            (include_str!("example8.txt"), 2),
            (include_str!("example9.txt"), 5),
            (include_str!("examplea.txt"), 30),
        ];
        for (input, expected) in cases {
            assert_eq!(part1(input), Ok(expected));
        }
    }

    #[test]
    fn part2_all_examples() {
        let cases: [(&str, u64); 8] = [
            (include_str!("exampleb.txt"), 1),
            (include_str!("examplec.txt"), 1),
            (include_str!("exampled.txt"), 1),
            (include_str!("examplee.txt"), 1),
            (include_str!("examplef.txt"), 6),
            (include_str!("exampleg.txt"), 6),
            (include_str!("exampleh.txt"), 5),
            (include_str!("examplei.txt"), 196),
        ];
        for (input, expected) in cases {
            assert_eq!(part2(input), Ok(expected));
        }
    }
}
