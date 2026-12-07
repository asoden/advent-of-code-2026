advent_of_code::solution!(6);

use ahash::{HashMap, HashMapExt};

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut wires = HashMap::new();
    for line in input.trim_end().lines() {
        let (left, right) = line.split_once("-").unwrap();
        let connections: Vec<u32> = right.split(',').map(|item| item.parse().unwrap()).collect();
        let left = left.parse::<u32>().unwrap();

        wires
            .entry(left)
            .and_modify(|entry: &mut Vec<u32>| {
                for &connection in &connections {
                    if !entry.contains(&connection) {
                        entry.push(connection);
                    }
                }
            })
            .or_insert(connections.clone());

        for connection in connections {
            wires
                .entry(connection)
                .and_modify(|entry| {
                    if !entry.contains(&left) {
                        entry.push(left);
                    }
                })
                .or_insert(vec![left]);
        }
    }

    wires
}

fn find_corner(lights: &HashMap<u32, Vec<u32>>) -> u32 {
    lights
        .iter()
        .find(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .unwrap()
}

fn make_grid(lights: HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    let size = lights.keys().len().isqrt();

    let mut grid = vec![Vec::with_capacity(size); size];

    grid
}

pub fn part_one(input: &str) -> Option<u64> {
    let mappings = parse(input);

    dbg!(mappings);
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
