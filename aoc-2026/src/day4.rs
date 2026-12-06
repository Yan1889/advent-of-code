use std::{fs::read_to_string, time::Instant};

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let mut result = 0;

    for l in read_to_string("input/day4.txt").unwrap().lines() {
        for i in 1..=l.len() {
            if works(l.as_bytes(), l.as_bytes()[..i].to_vec()) {
                result += i;
                break;
            }
        }
    }

    println!(
        "solution for day 4, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let mut result = 0;
    let input = read_to_string("input/day4.txt").unwrap().replace("\n", "");
    for i in 1..input.len() {
        if works(input.as_bytes(), input.as_bytes()[..i].to_vec()) {
            result += i;
            break;
        }
    }

    println!(
        "solution for day 4, part 2: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn works(total: &[u8], mut pattern: Vec<u8>) -> bool {
    for xs in total.chunks(pattern.len()) {
        for i in 0..pattern.len().min(xs.len()) {
            match (xs[i], pattern[i]) {
                (b'?', _) => {}
                (x, b'?') => pattern[i] = x,
                (x, y) if x != y => return false,
                _ => {}
            }
        }
    }
    true
}
