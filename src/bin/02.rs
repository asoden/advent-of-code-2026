advent_of_code::solution!(2);

use std::ops::Sub;

#[derive(Copy, Clone, Debug)]
enum Roygbv {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Roygbv {
    fn next_farthest(self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
        }
    }
}

impl From<char> for Roygbv {
    fn from(value: char) -> Self {
        match value {
            'r' => Roygbv::Red,
            'o' => Roygbv::Orange,
            'y' => Roygbv::Yellow,
            'g' => Roygbv::Green,
            'b' => Roygbv::Blue,
            'v' => Roygbv::Violet,
            _ => unreachable!("invalid instruction"),
        }
    }
}

impl Sub for Roygbv {
    type Output = u64;

    fn sub(self, rhs: Self) -> Self::Output {
        match rhs {
            Self::Red => match self {
                Self::Red => 6,
                Self::Orange => 1,
                Self::Yellow => 2,
                Self::Green => 3,
                Self::Blue => 4,
                Self::Violet => 5,
            },
            Self::Orange => match self {
                Self::Red => 5,
                Self::Orange => 6,
                Self::Yellow => 1,
                Self::Green => 2,
                Self::Blue => 3,
                Self::Violet => 4,
            },
            Self::Yellow => match self {
                Self::Red => 4,
                Self::Orange => 5,
                Self::Yellow => 6,
                Self::Green => 1,
                Self::Blue => 2,
                Self::Violet => 3,
            },
            Self::Green => match self {
                Self::Red => 3,
                Self::Orange => 4,
                Self::Yellow => 5,
                Self::Green => 6,
                Self::Blue => 1,
                Self::Violet => 2,
            },
            Self::Blue => match self {
                Self::Red => 2,
                Self::Orange => 3,
                Self::Yellow => 4,
                Self::Green => 5,
                Self::Blue => 6,
                Self::Violet => 1,
            },
            Self::Violet => match self {
                Self::Red => 1,
                Self::Orange => 2,
                Self::Yellow => 3,
                Self::Green => 4,
                Self::Blue => 5,
                Self::Violet => 6,
            },
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut current = Roygbv::Red;
    let mut total = 0;

    for instruction in input.trim_end().chars() {
        let next: Roygbv = instruction.into();

        total += next - current;
        current = next;
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut rvbgyo = vec![0; 6];
    let mut total = 0;
    let mut current = Roygbv::Red;

    for instruction in input.trim_end().chars() {
        match instruction {
            'r' => rvbgyo[0] += 1,
            'v' => rvbgyo[1] += 1,
            'b' => rvbgyo[2] += 1,
            'g' => rvbgyo[3] += 1,
            'y' => rvbgyo[4] += 1,
            'o' => rvbgyo[5] += 1,
            _ => unreachable!("bad input"),
        }
    }

    let mut instructions = Vec::with_capacity(input.trim_end().len());

    for count in rvbgyo {
        for _ in 0..count {
            instructions.push(current);
        }
        current = current.next_farthest();
    }

    let mut current = Roygbv::Red;

    for next in instructions {
        total += next - current;
        current = next;
    }

    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(33));
    }
}
