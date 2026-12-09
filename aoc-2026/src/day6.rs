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

    // let placements = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
    let placements = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let mut mat = vec![];
    for (i, (x_new, y_new)) in placements {
        let (x, y) = coords[&i];
        mat.push(vec![x as f64, y as f64, 1.0, 0.0, 0.0, 0.0, x_new as f64]);
        mat.push(vec![0.0, 0.0, 0.0, x as f64, y as f64, 1.0, y_new as f64]);
    }
    let [a, b, c, d, e, f] = solve_linear_equations(mat).try_into().unwrap();

    let (x, y) = coords[&2026];
    let x_new = a * x as f64 + b * y as f64 + c;
    let y_new = d * x as f64 + e * y as f64 + f;
    let result = format!("{},{}", x_new.round(), y_new.round());
    println!(
        "solution for day 6, part 2: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn get_coordinates(adj: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (usize, usize)> {
    let n = adj.len().isqrt();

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
        let additional = depth.saturating_sub(n - 1);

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

fn solve_linear_equations(mut mat: Vec<Vec<f64>>) -> Vec<f64> {
    let n = mat.len();
    for row in &mat {
        assert_eq!(n + 1, row.len());
    }
    for i in 0..n {
        // solve equation i
        // first set mat[i][i] to 1 by dividing row by mat[i][i]
        if mat[i][i].abs() < 1e-5 {
            // find a row that r where mat[r][i] != 0
            let i_new = (i..n).find(|&r| mat[r][i].abs() > 1e-5).unwrap();
            (mat[i], mat[i_new]) = (mat[i_new].clone(), mat[i].clone());
        }
        let factor = mat[i][i];
        for j in i..n + 1 {
            mat[i][j] /= factor;
        }
        // then subtract equation i from all the others rs by mat[r][i]
        for r in 0..n {
            if r == i {
                continue;
            }
            let factor = mat[r][i];
            for j in i..n + 1 {
                mat[r][j] -= factor * mat[i][j];
            }
        }
    }
    mat.into_iter().map(|r| *r.last().unwrap()).collect()
}
