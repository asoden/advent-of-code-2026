advent_of_code::solution!(1);

use ahash::HashMap;

fn parse(input: &str) -> HashMap<u64, u64> {
    let mut map = HashMap::default();

    for line in input.trim_end().lines() {
        *map.entry(line.parse().unwrap()).or_default() += 1;
    }

    map
}

fn big_vec(input: &str) -> u64 {
    let mut big_vec = vec![0; 1_000];

    for gizmo in input.trim_end().lines() {
        big_vec[gizmo.parse::<usize>().unwrap()] += 1;
    }

    let mut first = (0, 0);
    let mut second = (0, 0);
    let mut third = (0, 0);

    for (i, count) in big_vec.into_iter().enumerate() {
        if count >= first.1 {
            (first, second, third) = ((i, count), first, second);
        } else if count >= second.1 {
            (second, third) = ((i, count), second);
        } else if count >= third.1 {
            third = (i, count);
        }
    }

    (first.0 * second.0 * third.0) as u64
}

fn small_vec(input: &str) -> u64 {
    let mut big_vec = vec![0; 1_000];

    for gizmo in input.trim_end().lines() {
        big_vec[gizmo.parse::<usize>().unwrap()] += 1;
    }

    let mut first = (0, usize::MAX);
    let mut second = (0, usize::MAX);
    let mut third = (0, usize::MAX);

    for (i, count) in big_vec.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        if count < first.1 {
            (first, second, third) = ((i, count), first, second);
        } else if count < second.1 {
            (second, third) = ((i, count), second);
        } else if count < third.1 {
            third = (i, count);
        }
    }

    (first.0 * second.0 * third.0) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(big_vec(input))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(small_vec(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
