use std::{collections::HashMap, fs::read_to_string, time::Instant};

use itertools::Itertools;

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let result = get_frequency_map()
        .into_iter()
        .sorted_by_key(|&(_id, freq)| -freq)
        .map(|(id, _freq)| id)
        .take(3)
        .product::<usize>();

    println!(
        "solution for day 1, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let result = get_frequency_map()
        .into_iter()
        // removed '-' from part 1
        .sorted_by_key(|&(_id, freq)| freq)
        .map(|(id, _freq)| id)
        .take(3)
        .product::<usize>();

    println!(
        "solution for day 1, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn get_frequency_map() -> HashMap<usize, i32> {
    let ids = read_to_string("input/day1.txt")
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect::<Vec<usize>>();

    // use a hashmap to map id to frequency
    let mut map = HashMap::new();
    for id in ids {
        *map.entry(id).or_insert(0) += 1;
    }
    map
}
