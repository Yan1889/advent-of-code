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
pub fn part2() {}
