advent_of_code::solution!(10);

use pathfinding::{directed::astar::astar, prelude::dijkstra};
use rayon::prelude::*;

fn parse(input: &str) -> Vec<Vec<Vec<u8>>> {
    input
        .trim_end()
        .split("\n\n")
        .map(|section| {
            section
                .lines()
                .map(|line| line.as_bytes().to_vec())
                .collect()
        })
        .collect()
}

fn find_successors(state: &(i32, i32), grid: &[Vec<u8>]) -> Vec<((i32, i32), u32)> {
    let mut potential = vec![];

    let (x, y) = state;

    for (adj_x, adj_y) in get_adjacent(grid, *x, *y) {
        let cell = grid[adj_y as usize][adj_x as usize];
        if cell != b'#' {
            potential.push(((adj_x, adj_y), 1));
        }
    }
    potential
}

fn get_adjacent(grid: &[Vec<u8>], x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> + '_ {
    let width = grid[0].len() as i32;
    let height = grid.len() as i32;
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .filter(move |(delta_x, delta_y)| {
            x + delta_x >= 0 && x + delta_x < width && y + delta_y >= 0 && y + delta_y < height
        })
        .map(move |(delta_x, delta_y)| {
            let new_x = x + delta_x;
            let new_y = y + delta_y;
            (new_x, new_y)
        })
}

fn find_broadcast_successors(
    state: &Vec<(i32, i32)>,
    grid: &[Vec<u8>],
) -> Vec<(Vec<(i32, i32)>, u32)> {
    let width = grid[0].len() as i32;
    let height = grid.len() as i32;
    let mut potential = vec![];

    for (delta_x, delta_y) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter() {
        let modified: Vec<(i32, i32)> = state
            .iter()
            .map(|(x, y)| {
                let new_x = x + delta_x;
                let new_y = y + delta_y;
                if new_x >= 0
                    && new_x < width
                    && new_y >= 0
                    && new_y < height
                    && grid[new_y as usize][new_x as usize] != b'#'
                {
                    return (new_x, new_y);
                }
                (*x, *y)
            })
            .collect();

        if modified != *state {
            potential.push((modified, 1));
        }
    }

    potential
}

fn find_starts(grid: &[Vec<u8>]) -> Vec<(i32, i32)> {
    let mut starts = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == b'@' {
                starts.push((x as i32, y as i32));
            }
        }
    }

    starts
}

fn find_shelters(grid: &[Vec<u8>]) -> Vec<(i32, i32)> {
    let mut shelters = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                shelters.push((x as i32, y as i32));
            }
        }
    }

    shelters
}

fn taxicab_distance(p1: (i32, i32), p2: (i32, i32)) -> u32 {
    p1.0.abs_diff(p2.0) + p1.1.abs_diff(p2.1)
}

pub fn part_one(input: &str) -> Option<u64> {
    let maps = parse(input);

    Some(
        maps.into_iter()
            .map(|grid| {
                find_starts(&grid)
                    .into_iter()
                    .map(|start| {
                        dijkstra(
                            &start,
                            |state| find_successors(state, &grid),
                            |(x, y)| grid[*y as usize][*x as usize] == b'S',
                        )
                        .unwrap()
                        .1 as u64
                    })
                    .sum::<u64>()
            })
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let maps = parse(input);

    Some(
        maps.into_par_iter()
            .map(|grid| {
                let shelters = find_shelters(&grid);
                astar(
                    &find_starts(&grid),
                    |state| find_broadcast_successors(state, &grid),
                    |bot_positions| {
                        bot_positions
                            .iter()
                            .zip(shelters.iter())
                            .map(|(bot, shelter)| taxicab_distance(*bot, *shelter))
                            .max()
                            .unwrap()
                    },
                    |bot_positions| {
                        bot_positions
                            .iter()
                            .all(|(x, y)| grid[*y as usize][*x as usize] == b'S')
                    },
                )
                .unwrap()
                .1 as u64
            })
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
