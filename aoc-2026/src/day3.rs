use std::{fs::read_to_string, time::Instant};

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let grid = get_grid();
    let n = grid.len();
    let mut result = 0;
    // a square is described by 3 numbers (x, y, z)
    // (x|y) is the top left corner and z is the side length
    for x in 0..n {
        for y in 0..n {
            if grid[x][y] == '.' {
                continue;
            }
            for z in 1..n {
                if x + z < n
                    && y + z < n
                    && grid[x][y + z] == '#'
                    && grid[x + z][y] == '#'
                    && grid[x + z][y + z] == '#'
                {
                    result += 1;
                }
            }
        }
    }
    println!(
        "solution for day 3, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let grid = get_grid();
    let n = grid.len();
    let mut result = 0;
    // a square is described by 4 numbers (x, y, dx, dy)
    // (x|y) is the top left corner and dx, dy are the offsets
    for x in 0..n as i32 {
        for y in 0..n as i32 {
            if grid[x as usize][y as usize] == '.' {
                continue;
            }
            for dx in 0..n as i32 {
                for dy in 1..n as i32 {
                    let corners = [
                        [x + dx, y + dy],
                        [x - dy, y + dx],
                        [x + dx - dy, y + dx + dy],
                    ];
                    if corners.into_iter().all(|[x, y]| {
                        (0..n as i32).contains(&x)
                            && (0..n as i32).contains(&y)
                            && grid[x as usize][y as usize] == '#'
                    }) {
                        result += 1;
                    }
                }
            }
        }
    }
    println!(
        "solution for day 3, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn get_grid() -> Vec<Vec<char>> {
    read_to_string("input/day3.txt")
        .unwrap()
        .lines()
        .map(|l| l.chars().collect())
        .collect()
}
