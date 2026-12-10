use std::hash::{DefaultHasher, Hash, Hasher};

advent_of_code::solution!(9);

// map connection directions
const WALL: u8 = 0b00000000;
const TB: u8 = 0b00000011;
const LR: u8 = 0b00001100;
const BR: u8 = 0b00001010;
const LB: u8 = 0b00000110;
const TR: u8 = 0b00001001;
const LT: u8 = 0b00000101;
const ALL: u8 = 0b00001111;

const ORTHOGONAL: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .trim_end()
        .lines()
        .map(|line| {
            line.as_bytes()
                .iter()
                .map(|b| match &b {
                    b'.' => ALL,
                    b'#' => WALL,
                    b'|' => TB,
                    b'-' => LR,
                    b'F' => BR,
                    b'7' => LB,
                    b'L' => TR,
                    b'J' => LT,
                    _ => unreachable!("bad input"),
                })
                .collect()
        })
        .collect()
}

#[inline]
fn set_corners(grid: &mut [Vec<u8>]) {
    let height = grid.len();
    let width = grid[0].len();
    grid[0][0] = BR;
    grid[0][width - 1] = LB;
    grid[height - 1][0] = TR;
    grid[height - 1][width - 1] = LT;
}

fn get_adjacent(grid: &[Vec<u8>], x: i32, y: i32) -> impl Iterator<Item = u8> {
    let height = grid.len();
    let width = grid[0].len();
    ORTHOGONAL
        .iter()
        .filter_map(move |(dx, dy)| {
            let target_x = x + dx;
            let target_y = y + dy;
            (target_x >= 0
                && target_y >= 0
                && (target_x as usize) < width
                && (target_y as usize) < height)
                .then_some((target_x, target_y))
        })
        .map(|(new_x, new_y)| grid[new_y as usize][new_x as usize])
}

fn fill_out(grid: &mut [Vec<u8>]) {
    set_corners(grid);

    let mut modified = true;
    while modified {
        modified = false;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != ALL {
                    continue;
                }
                let neighbors = get_adjacent(grid, x as i32, y as i32).collect::<Vec<u8>>();

                for i in neighbors {
                    grid[y][x] &= i;
                }
                if grid[y][x] != ALL {
                    modified = true;
                }
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse(input);

    fill_out(&mut grid);

    dbg!(grid);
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
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
