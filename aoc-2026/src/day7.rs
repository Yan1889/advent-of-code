use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
    time::Instant,
};

use crate::day7::Dependency::{Between, Constant, NextTo, Offset};

pub fn part1() {
    let start_time = Instant::now();
    let env = get_env();
    let (x, y) = eval_any("SHOVEL", &mut HashSet::new(), &env).unwrap();
    println!(
        "solution for day 7, part 1: {x},{y} (found in {:?})",
        start_time.elapsed()
    );
}

pub fn part2() {
    let start_time = Instant::now();
    // let env = get_env();
    let (x, y) = (-1, -1); // eval_any("X", &mut HashSet::new(), &env).unwrap();
    println!(
        "solution for day 7, part 2: {x},{y} (found in {:?})",
        start_time.elapsed()
    );
}

fn get_env() -> HashMap<String, Vec<Dependency>> {
    let input = read_to_string("input/day7.txt").unwrap();
    let mut env = HashMap::<String, Vec<Dependency>>::new();

    for l in input.lines() {
        // <id> is at <x>,<y>
        // <id> is between <id> and <id>
        // <id> is <dx>,<dy> from <id>
        let mut it = l.split_whitespace();
        let id = it.next().unwrap().to_string();
        it.next().unwrap(); // skip "is"

        if l.contains("is at") {
            it.next().unwrap(); // skip "at"
            let mut it = it.next().unwrap().split(",");
            let x = it.next().unwrap().parse::<i32>().unwrap();
            let y = it.next().unwrap().parse::<i32>().unwrap();
            env.insert(id, vec![Constant(x, y)]);
        } else if l.contains("is between") {
            it.next().unwrap(); // skip "between"
            let id_a = it.next().unwrap().to_string();
            it.next().unwrap(); // skip "and"
            let id_b = it.next().unwrap().to_string();

            // id = (id_a + id_b) / 2
            // 2 * id = id_a + id_b
            // id_a = 2 * id - id_b
            // id_b = 2 * id - id_a
            env.entry(id.clone())
                .or_default()
                .push(Between(id_a.clone(), id_b.clone()));
            env.entry(id_a.clone())
                .or_default()
                .push(NextTo(id.clone(), id_b.clone()));
            env.entry(id_b).or_default().push(NextTo(id, id_a));
        } else {
            let mut it_d = it.next().unwrap().split(",");
            let dx = it_d.next().unwrap().parse::<i32>().unwrap();
            let dy = it_d.next().unwrap().parse::<i32>().unwrap();
            it.next().unwrap(); // skip "from"
            let id_other = it.next().unwrap().to_string();
            env.entry(id.clone())
                .or_default()
                .push(Offset(id_other.clone(), dx, dy));
            env.entry(id_other).or_default().push(Offset(id, -dx, -dy));
        }
    }
    env
}

enum Dependency {
    Constant(i32, i32),
    Between(String, String),
    NextTo(String, String),
    Offset(String, i32, i32),
}

fn eval_any(
    id: &str,
    used: &mut HashSet<String>,
    env: &HashMap<String, Vec<Dependency>>,
) -> Option<(i32, i32)> {
    used.insert(id.to_string());
    env[id]
        .iter()
        .filter_map(|d| eval_single(d, used, env))
        .next()
}

fn eval_single(
    d: &Dependency,
    used: &mut HashSet<String>,
    env: &HashMap<String, Vec<Dependency>>,
) -> Option<(i32, i32)> {
    match d {
        Constant(x, y) => Some((*x, *y)),
        Between(id_a, id_b) if !used.contains(id_a) && !used.contains(id_a) => {
            let (x1, y1) = eval_any(id_a, used, env)?;
            let (x2, y2) = eval_any(id_b, used, env)?;
            Some(((x1 + x2) / 2, (y1 + y2) / 2))
        }
        NextTo(id_a, id_b) if !used.contains(id_a) && !used.contains(id_a) => {
            let (x1, y1) = eval_any(id_a, used, env)?;
            let (x2, y2) = eval_any(id_b, used, env)?;
            Some((2 * x1 - x2, 2 * y1 - y2))
        }
        Offset(id, dx, dy) if !used.contains(id) => {
            eval_any(id, used, env).map(|(x, y)| (x + dx, y + dy))
        }
        _ => None,
    }
}
