use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
    time::Instant,
};

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let adj = get_adj();
    let result = get_center(&adj);

    println!(
        "solution for day 6, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let adj = get_adj();
    let coords = get_coordinates(&adj);
}

fn get_coordinates(adj: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (usize, usize)> {
    // assign "random" coordinates for the nodes (lights)
    let mut coordinates = HashMap::<usize, (usize, usize)>::new();

    // get a random corner and set it to (0|0)
    let (corner, neighbors) = adj.iter().find(|(_i, js)| js.len() == 2).unwrap();
    coordinates.insert(*corner, (0, 0));

    let mut front_prev = vec![*corner];
    let mut front_curr = vec![neighbors[0], neighbors[1]];

    let mut depth = 0_usize;
    while front_curr.len() > 1 {
        depth += 1;
        let additional = depth.saturating_sub(front_curr.len());

        // insert the current front
        for i in 0..front_curr.len() {
            let t = (depth - i - additional, i + additional);
            coordinates.insert(front_curr[i], t);
        }
        // start new front
        let mut front_next = Vec::new();
        for i in 1..front_curr.len() {
            front_next.push(
                *adj[&front_curr[i - 1]]
                    .iter()
                    .find(|n| adj[&front_curr[i]].contains(n) && !front_prev.contains(n))
                    .unwrap(),
            );
        }
        if adj[&front_curr[0]].len() == 3 && front_curr.len() > depth {
            // add first
            front_next.insert(
                0,
                *adj[&front_curr[0]]
                    .iter()
                    .find(|&&x| x != front_prev[0] && x != front_next[0])
                    .unwrap(),
            );
            // add last
            front_next.push(
                *adj[front_curr.last().unwrap()]
                    .iter()
                    .find(|&x| x != front_prev.last().unwrap() && x != front_next.last().unwrap())
                    .unwrap(),
            );
        }

        (front_prev, front_curr) = (front_curr, front_next);
    }

    coordinates.insert(
        front_curr[0],
        (adj.len().isqrt() - 1, adj.len().isqrt() - 1),
    );

    for i in 0..3 {
        for j in 0..3 {
            let x = &coordinates.iter().find(|&(_k, v)| *v == (i, j)).unwrap().0;
            print!("{x}");
        }
        println!();
    }
    coordinates
}

fn get_center(adj: &HashMap<usize, Vec<usize>>) -> usize {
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
    queue.pop_front().unwrap()
}

fn get_adj() -> HashMap<usize, Vec<usize>> {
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
    adj
}
