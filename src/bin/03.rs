advent_of_code::solution!(3);

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .trim_end()
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse(input);
    let mut squares = 0;

    let height = grid.len();
    let width = grid[0].len();

    for (y, row) in grid.iter().take(height - 1).enumerate() {
        for (x, &cell) in row.iter().take(width - 1).enumerate() {
            if cell == b'#' {
                let square_size = (width - x).min(height - y);
                for corner_length in 1..square_size {
                    if grid[y + corner_length][x] == b'#'
                        && grid[y][x + corner_length] == b'#'
                        && grid[y + corner_length][x + corner_length] == b'#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse(input);
    let mut squares = 0;

    let height = grid.len();
    let width = grid[0].len();

    for x1 in 0..width {
        for x2 in (x1 + 1)..width {
            let square_size = x2 - x1;

            for y1 in 0..(height - square_size) {
                let y2 = y1 + square_size;

                for corner_offset in 0..square_size {
                    if grid[y1][x1 + corner_offset] == b'#'
                        && grid[y1 + corner_offset][x2] == b'#'
                        && grid[y2][x2 - corner_offset] == b'#'
                        && grid[y2 - corner_offset][x1] == b'#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
