advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<usize> {
    Some(
        input
            .trim_end()
            .lines()
            .map(|line| {
                let barcode = line.as_bytes();

                (1..barcode.len())
                    .find(|&size| {
                        (0..size).all(|i| {
                            let mut sub_string = barcode[i..]
                                .iter()
                                .step_by(size)
                                .filter(|color| **color != b'?');

                            sub_string
                                .next()
                                .is_none_or(|first| sub_string.all(|color| color == first))
                        })
                    })
                    .unwrap_or(barcode.len())
            })
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    let binding = input.replace("\n", "");
    let barcode = binding.as_bytes();

    Some(
        (1..barcode.len())
            .find(|&size| {
                (0..size).all(|i| {
                    let mut sub_string = barcode[i..]
                        .iter()
                        .step_by(size)
                        .filter(|color| **color != b'?');

                    sub_string
                        .next()
                        .is_none_or(|first| sub_string.all(|color| color == first))
                })
            })
            .unwrap_or(barcode.len()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
