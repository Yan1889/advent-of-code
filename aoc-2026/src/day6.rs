use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
    time::Instant,
};

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    // make adjacency list
    let mut adj = HashMap::<usize, Vec<usize>>::new();
    for l in read_to_string("input/day6.txt").unwrap().lines() {
        let mut it = l.split("-");
        let i = it.next().unwrap().parse::<usize>().unwrap();
        for j in it.next().unwrap().split(",") {
            let j = j.parse::<usize>().unwrap();
            adj.entry(j).or_default().push(i);
            adj.entry(i).or_default().push(j);
        }
    }
    // multi source bfs from the 4 corners,
    // last node (light) standing is the center
    let mut queue = adj
        .iter()
        .filter(|(_i, js)| js.len() == 2)
        .map(|(i, _js)| i)
        .copied()
        .collect::<VecDeque<usize>>();

    let mut visited = queue.iter().copied().collect::<HashSet<usize>>();

    while queue.len() > 1 {
        let size = queue.len();
        for _ in 0..size {
            for &j in &adj[&queue.pop_front().unwrap()] {
                if visited.insert(j) {
                    queue.push_back(j);
                }
            }
        }
    }
    let result = queue.pop_front().unwrap();
    println!(
        "solution for day 6, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {}
