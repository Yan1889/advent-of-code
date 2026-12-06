use std::{fs::read_to_string, time::Instant};

const ORDER: &[u8] = b"roygbv";

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let input = read_to_string("input/day2.txt").unwrap();
    let mut curr_index = 0;
    let mut result = 0;

    for target in input.trim().bytes() {
        // make 1 initial step
        curr_index = (curr_index + 1) % ORDER.len();
        result += 1;

        // make more steps until the target is reached
        while ORDER[curr_index] != target {
            curr_index = (curr_index + 1) % ORDER.len();
            result += 1;
        }
    }

    println!(
        "solution for day 2, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let input = read_to_string("input/day2.txt").unwrap();

    // array is better than hashmap
    let mut freq = [0; ORDER.len()];
    for c in input.trim().bytes() {
        freq[ORDER.iter().position(|&x| x == c).unwrap()] += 1;
    }
    let mut result = 0;
    let mut curr_index = 0;

    for _ in 0..input.trim().len() {
        result += ORDER.len();
        for i in 0..ORDER.len() {
            let next = (curr_index - i + ORDER.len()) % ORDER.len();
            if freq[next] > 0 {
                curr_index = next;
                freq[next] -= 1;
                break;
            }
            result -= 1;
        }
    }

    println!(
        "solution for day 2, part 2: {result} (found in {:?})",
        start_time.elapsed()
    );
}
