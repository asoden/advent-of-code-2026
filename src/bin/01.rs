advent_of_code::solution!(1);

use ahash::HashMap;

fn parse(input: &str) -> HashMap<u64, u64> {
    let mut map = HashMap::default();

    for line in input.trim_end().lines() {
        *map.entry(line.parse().unwrap()).or_default() += 1;
    }

    map
}

pub fn part_one(input: &str) -> Option<u64> {
    let gizmos = parse(input);
    let mut gizmos: Vec<_> = gizmos.into_iter().collect();
    gizmos.sort_unstable_by_key(|&(_, value)| value);

    gizmos
        .into_iter()
        .rev()
        .take(3)
        .map(|(key, _)| key)
        .reduce(|acc, x| x * acc)
}

pub fn part_two(input: &str) -> Option<u64> {
    let gizmos = parse(input);
    let mut gizmos: Vec<_> = gizmos.into_iter().collect();
    gizmos.sort_unstable_by_key(|&(_, value)| value);

    gizmos
        .into_iter()
        .take(3)
        .map(|(key, _)| key)
        .reduce(|acc, x| x * acc)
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
