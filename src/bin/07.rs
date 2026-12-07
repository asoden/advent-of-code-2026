advent_of_code::solution!(7);

use std::collections::VecDeque;

use ahash::HashMap;

#[derive(Debug, Clone, Copy)]
enum Coordinate<'item> {
    Position { x: i32, y: i32 },
    Offset { dx: i32, dy: i32, label: &'item str },
    Between { a: &'item str, b: &'item str },
}

fn parse<'a>(input: &'a str) -> HashMap<&'a str, Coordinate<'a>> {
    input
        .trim_end()
        .lines()
        .map(|line| {
            let (label, rest) = line.split_once(" is ").unwrap();

            let coordinate = match rest {
                x if x.starts_with("a") => {
                    let (_, coords) = x.split_once(" ").unwrap();
                    let (x, y) = coords
                        .split_once(',')
                        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
                        .unwrap();

                    Coordinate::Position { x, y }
                }
                x if x.starts_with("b") => {
                    let (a, b) = x[8..].split_once(" and ").unwrap();
                    Coordinate::Between { a, b }
                }
                x => {
                    let (offsets, label) = x.split_once(" from ").unwrap();
                    let (dx, dy) = offsets
                        .split_once(",")
                        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
                        .unwrap();
                    Coordinate::Offset { dx, dy, label }
                }
            };

            (label, coordinate)
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let mut instructions = parse(input);

    let mut todo = VecDeque::new();
    todo.push_back("SHOVEL");

    while let Some(current) = todo.pop_back() {
        let instruction = instructions.get(current).unwrap();
        let result = match instruction {
            Coordinate::Position { .. } => continue,
            Coordinate::Offset { dx, dy, label } => match instructions.get(label).unwrap() {
                Coordinate::Position { x, y } => Coordinate::Position {
                    x: x + *dx,
                    y: y + *dy,
                },
                _ => {
                    todo.push_back(current);
                    todo.push_back(*label);
                    continue;
                }
            },
            Coordinate::Between { a, b } => {
                match (instructions.get(a).unwrap(), instructions.get(b).unwrap()) {
                    (
                        Coordinate::Position { x: x1, y: y1 },
                        Coordinate::Position { x: x2, y: y2 },
                    ) => Coordinate::Position {
                        x: (x1 + x2) / 2,
                        y: (y1 + y2) / 2,
                    },
                    _ => {
                        todo.push_back(current);
                        todo.push_back(*a);
                        todo.push_back(*b);
                        continue;
                    }
                }
            }
        };

        instructions.entry(current).and_modify(|e| *e = result);
    }

    let Some(Coordinate::Position { x, y }) = instructions.get("SHOVEL") else {
        unreachable!("position is known here")
    };

    Some(format!("{x},{y}"))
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
        assert_eq!(result, Some("10185,13797".into()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
