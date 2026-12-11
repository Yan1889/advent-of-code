use std::{fs::read_to_string, time::Instant};

pub fn part1() {
    let start_time = Instant::now();
    let input = read_to_string("input/day8.txt").unwrap();
    let mut it = input.lines();
    let mut password = it.next().unwrap()["Seed: ".len()..].to_string();
    let start = it.next().unwrap()["Password start: ".len()..]
        .parse::<usize>()
        .unwrap();
    let length = it.next().unwrap()["Password length: ".len()..]
        .parse::<usize>()
        .unwrap();

    // naive approach with string building
    for i in 1.. {
        if password.len() > start + length {
            break;
        }
        let additional = password[i - 1..2 * i - 1].chars().rev().collect::<String>();
        password.push_str(&additional);
    }
    let result = &password[start - 1..start - 1 + length];
    println!(
        "solution for day 8, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

pub fn part2() {
    let start_time = Instant::now();

    let input = read_to_string("input/day8.txt").unwrap();
    let mut it = input.lines();
    let seed = it.next().unwrap()["Seed: ".len()..].to_string();
    let start = it.next().unwrap()["Password start: ".len()..]
        .parse::<usize>()
        .unwrap()
        + 100000000000000;
    let length = it.next().unwrap()["Password length: ".len()..]
        .parse::<usize>()
        .unwrap();

    let result = get_word(&seed, start, length);
    println!(
        "solution for day 8, part 2: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn get_word(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start + length - 1)
        .map(|i| seed.as_bytes()[get_index(i, seed.len())] as char)
        .collect()
}

fn get_index(i: usize, seed_length: usize) -> usize {
    if i < seed_length {
        return i;
    }
    let j = i - seed_length + 1;
    let n = get_triangle_interval(j);
    let delta = n * (n + 1) / 2 - j;
    let res = n + delta - 1;
    get_index(res, seed_length)
}

// "1-indexed"
fn get_triangle_interval(i: usize) -> usize {
    (((1 + 8 * i) as f64).sqrt() / 2.0 - 0.5).ceil() as _
}
