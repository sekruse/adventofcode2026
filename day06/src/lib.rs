use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

pub type Result<T> = std::result::Result<T, std::borrow::Cow<'static, str>>;

/// Part 1: construct adjacency list and "peel off" outer squares repeatedly to find the middle
pub fn part1(input: &str) -> Result<u64> {
    let mut adjacency_list = parse_full_adjacency_list(input)?;
    // Repeatedly "peel off" the outer square until there's only the middle left.
    while adjacency_list.len() > 1 {
        let mut outer_nodes = HashSet::new();
        for entry in &adjacency_list {
            if entry.1.len() < 4 {
                outer_nodes.insert(*entry.0);
            }
        }
        if outer_nodes.is_empty() {
            return Err(Cow::from("found no more outer nodes"));
        }
        for outer_node in &outer_nodes {
            adjacency_list.remove(outer_node);
        }
        let mut iter = adjacency_list.iter_mut();
        while let Some(entry) = iter.next() {
            entry.1.retain(|dst| !outer_nodes.contains(dst));
        }
    }
    adjacency_list
        .keys()
        .next()
        .ok_or(Cow::from("expected exactly one final element"))
        .map(|res| *res as u64)
}

/// Part 2: map out the graph positions completely to find node 2026
pub fn part2(input: &str) -> Result<(i32, i32)> {
    let adjacency_list = parse_full_adjacency_list(input)?;
    let mut coordinates: HashMap<i32, (i32, i32)> = HashMap::new();
    let mut field: HashMap<(i32, i32), i32> = HashMap::new();
    // We pick a random corner and define it to be at (0, 0). Actually, we go for the smallest for
    // determinism.
    let start_corner_node = *adjacency_list
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(k) } else { None })
        .min()
        .unwrap();
    let pos: (i32, i32) = (0, 0);
    coordinates.insert(start_corner_node, pos);
    field.insert(pos, start_corner_node);
    // We pick its two neighbors and define one as (1, 0) and the other one as (0, 1). We follow
    // them until their next corner. We sort for determinism.
    let start_edge_nodes = adjacency_list.get(&start_corner_node).unwrap();
    assert_eq!(start_edge_nodes.len(), 2);
    for (start_node, dir) in &[
        (*start_edge_nodes.iter().min().unwrap(), (1, 0)),
        (*start_edge_nodes.iter().max().unwrap(), (0, 1)),
    ] {
        let mut pos = *dir;
        let mut node = *start_node;
        coordinates.insert(node, pos);
        field.insert(pos, node);
        loop {
            // Find the neighbor that has not yet been visited and that is an edge.
            let mut neighbors = adjacency_list.get(&node).unwrap().clone();
            neighbors.retain(|n| {
                !coordinates.contains_key(n) && adjacency_list.get(n).unwrap().len() <= 3
            });
            assert_eq!(neighbors.len(), 1);
            node = *neighbors.first().unwrap();
            pos = (pos.0 + dir.0, pos.1 + dir.1);
            coordinates.insert(node, pos);
            field.insert(pos, node);
            // Stop when we hit a corner.
            if adjacency_list.get(&node).unwrap().len() == 2 {
                break;
            }
        }
    }
    // Now we map row by row by looking for common neighbors of already-placed nodes.
    let width = *coordinates.values().map(|(x, _)| x).max().unwrap() + 1;
    let height = *coordinates.values().map(|(_, y)| y).max().unwrap() + 1;
    for y in 1..height {
        for x in 1..width {
            let neighbor1 = field.get(&(x - 1, y)).unwrap();
            let candidates1 = adjacency_list.get(neighbor1).unwrap();
            let neighbor2 = field.get(&(x, y - 1)).unwrap();
            let candidates2 = adjacency_list.get(neighbor2).unwrap();
            let candidates: Vec<i32> = candidates1
                .iter()
                .filter_map(|c| {
                    if candidates2.contains(c) && !coordinates.contains_key(c) {
                        Some(*c)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(candidates.len(), 1);
            let node = *candidates.first().unwrap();
            let pos = (x, y);
            coordinates.insert(node, pos);
            field.insert(pos, node);
        }
    }

    // Transform the coordinate system based on the given numbers.
    // TODO: Automatically determine the transformation from current coordinates to given ones.
    for i in 1..=3 {
        println!(
            "Node {} is at ({}, {})",
            i,
            coordinates.get(&i).unwrap().0,
            coordinates.get(&i).unwrap().1
        );
    }
    let offset = (20, 26);
    let final_pos = coordinates.get(&2026).unwrap();
    Ok((final_pos.0 + offset.0, final_pos.1 + offset.1))
}

fn parse_full_adjacency_list(input: &str) -> Result<HashMap<i32, Vec<i32>>> {
    let adjacency_entries: Result<Vec<AdjacencyEntry>> = input
        .lines()
        .map(|line| {
            AdjacencyEntry::parse(line).map_err(|err| Cow::from(format!("'{}': {}", line, err)))
        })
        .collect();
    // Build a full adjacency list.
    let mut adjacency_list: HashMap<i32, Vec<i32>> = HashMap::new();
    for entry in adjacency_entries? {
        adjacency_list
            .entry(entry.src)
            .and_modify(|e| {
                for dst in &entry.dsts {
                    e.push(*dst);
                }
            })
            .or_insert_with(|| entry.dsts.clone());
        for dst in &entry.dsts {
            adjacency_list
                .entry(*dst)
                .and_modify(|e| e.push(entry.src))
                .or_insert_with(|| vec![entry.src]);
        }
    }
    Ok(adjacency_list)
}

#[derive(Debug, PartialEq, Eq)]
struct AdjacencyEntry {
    src: i32,
    dsts: Vec<i32>,
}

impl AdjacencyEntry {
    fn parse(spec: &str) -> Result<Self> {
        let mut iter = spec.chars();
        let mut result = AdjacencyEntry {
            src: 0,
            dsts: Vec::with_capacity(4),
        };
        let mut acc: i32 = 0;
        while let Some(ch) = iter.next() {
            match ch {
                '0'..='9' => acc = 10 * acc + ch.to_digit(10).expect("ch is 0..9") as i32,
                '-' => {
                    if result.src != 0 || acc == 0 {
                        return Err(Cow::from("unexpected '-', expected number"));
                    }
                    result.src = acc;
                    acc = 0;
                }
                ',' => {
                    if result.src == 0 || acc == 0 {
                        return Err(Cow::from("unexpected ',', expected number"));
                    }
                    result.dsts.push(acc);
                    acc = 0;
                }
                _ => return Err(Cow::from(format!("unexpected char: '{}'", ch))),
            }
        }
        if result.src == 0 {
            return Err(Cow::from("expected source spec terminated with '-'"));
        }
        if acc > 0 {
            result.dsts.push(acc);
        }
        if result.dsts.is_empty() {
            return Err(Cow::from(
                "expected one or more destination specs after '-'",
            ));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_adjacency_entry() {
        assert_eq!(
            AdjacencyEntry::parse("1-2,3"),
            Ok(AdjacencyEntry {
                src: 1,
                dsts: vec![2, 3]
            })
        );
        assert_eq!(
            AdjacencyEntry::parse("1-2,3,"),
            Ok(AdjacencyEntry {
                src: 1,
                dsts: vec![2, 3]
            })
        );
        assert_eq!(
            AdjacencyEntry::parse("6-9,8"),
            Ok(AdjacencyEntry {
                src: 6,
                dsts: vec![9, 8]
            })
        );
        assert_eq!(
            AdjacencyEntry::parse("112-12"),
            Ok(AdjacencyEntry {
                src: 112,
                dsts: vec![12]
            })
        );
        assert!(AdjacencyEntry::parse("1-").is_err());
        assert!(AdjacencyEntry::parse("-1,2").is_err());
        assert!(AdjacencyEntry::parse("1-1-2").is_err());
        assert!(AdjacencyEntry::parse("1-,2").is_err());
        assert!(AdjacencyEntry::parse("").is_err());
    }

    #[test]
    fn part1_all_examples() {
        assert_eq!(part1(include_str!("example-1.txt")), Ok(6))
    }

    #[test]
    fn part2_all_examples() {
        // TODO
    }
}
