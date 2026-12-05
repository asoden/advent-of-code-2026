advent_of_code::solution!(5);

use std::collections::VecDeque;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
enum FancyButton {
    Value { value: u32 },
    Multiply { value: u32 },
    Divide { value: u32 },
    Replace { a: u32, b: u32 },
    Oct,
    Backspace,
}

impl FancyButton {
    fn press(&self, display: u64) -> u64 {
        match *self {
            FancyButton::Value { value } => (display * 10) + value as u64,
            FancyButton::Multiply { value } => display * value as u64,
            FancyButton::Divide { value } => display / value as u64,
            FancyButton::Backspace => display / 10,
            FancyButton::Replace { a, b } => {
                let mut orig = display;
                let mut result = 0;
                let mut power = 1;

                while orig > 0 || power == 1 {
                    let digit = orig % 10;
                    result += power * if digit == a as u64 { b as u64 } else { digit };

                    orig /= 10;
                    power *= 10;
                }

                result
            }
            FancyButton::Oct => {
                let mut orig = display;
                let mut result = 0;
                let mut power = 1;

                while orig > 0 {
                    result += power * (orig % 8);
                    orig /= 8;
                    power *= 10;
                }

                result
            }
        }
    }
}

fn parse(input: &str) -> Vec<FancyButton> {
    input[1..input.len() - 2]
        .split("] [")
        .map(|button| match button {
            "bksp" => FancyButton::Backspace,
            "oct" => FancyButton::Oct,
            x if x.starts_with('/') => FancyButton::Divide {
                value: x[1..].parse().unwrap(),
            },
            x if x.starts_with('*') => FancyButton::Multiply {
                value: x[1..].parse().unwrap(),
            },
            x if x.contains("->") => {
                let (a, b) = x.split_once("->").unwrap();
                FancyButton::Replace {
                    a: a.parse().unwrap(),
                    b: b.parse().unwrap(),
                }
            }
            x => FancyButton::Value {
                value: x.parse().unwrap(),
            },
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<usize> {
    let buttons = parse(input);

    let mut queue = VecDeque::new();
    let mut seen = vec![false; 1_000];

    queue.push_back((0, 0));

    while let Some((display, presses)) = queue.pop_front() {
        if presses < 3 {
            for button in &buttons {
                let next = button.press(display);
                queue.push_back((next, presses + 1));
                seen[next as usize] = true;
            }
        }
    }

    seen.into_iter()
        .enumerate()
        .filter_map(|(i, seen)| seen.then_some(i))
        .sum::<usize>()
        .into()
}

pub fn part_two(input: &str) -> Option<usize> {
    let buttons = parse(input);

    let mut queue = VecDeque::new();
    let mut seen = vec![false; 10_000];

    queue.push_back((0, 0));

    while let Some((display, presses)) = queue.pop_front() {
        for button in &buttons {
            let next = button.press(display);
            if next < 10_000 && !seen[next as usize] {
                queue.push_back((next, presses + 1));
                seen[next as usize] = true;
            }
        }
    }

    seen.into_iter()
        .enumerate()
        .filter_map(|(i, seen)| seen.then_some(i))
        .sum::<usize>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
