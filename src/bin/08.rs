advent_of_code::solution!(8);

fn parse(input: &str) -> (&[u8], usize, usize) {
    let mut lines_iter = input.trim_end().lines();
    let (_, seed) = lines_iter.next().unwrap().rsplit_once(" ").unwrap();
    let start = lines_iter
        .next()
        .unwrap()
        .rsplit_once(" ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    let length = lines_iter
        .next()
        .unwrap()
        .rsplit_once(" ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    (seed.as_bytes(), start, length)
}

fn get_letter_index(seed: &[u8], mut i: usize) -> u8 {
    if i < seed.len() {
        return seed[i];
    }

    i -= seed.len();

    // triangle root: https://en.wikipedia.org/wiki/Triangular_number#Triangular_roots_and_tests_for_triangular_numbers
    let root = ((8 * i + 1).isqrt() - 1) / 2;

    let n = root * (root + 1) / 2;

    get_letter_index(seed, 2 * root - (i - n))
}

fn anti_cryptography(seed: &[u8], start: usize, length: usize) -> String {
    let mut result = String::with_capacity(length);

    for i in start..start + length {
        result.push(get_letter_index(seed, i - 1) as char);
    }
    result
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input);

    Some(anti_cryptography(seed, start, length))
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input);

    Some(anti_cryptography(seed, start + 100000000000000, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".into()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".into()));
    }
}
