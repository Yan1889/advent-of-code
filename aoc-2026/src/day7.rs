use std::{collections::HashMap, fs::read_to_string, time::Instant};

use crate::day7::Point::{Between, Constant, Offset};

pub fn part1() {
    let start_time = Instant::now();

    let input = read_to_string("input/day7.txt").unwrap();
    let mut env = HashMap::<String, Point>::new();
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
            env.insert(id, Constant(x, y));
        } else if l.contains("is between") {
            it.next().unwrap(); // skip "between"
            let id_a = it.next().unwrap().to_string();
            it.next().unwrap(); // skip "and"
            let id_b = it.next().unwrap().to_string();
            env.insert(id, Between(id_a, id_b));
        } else {
            let mut it_d = it.next().unwrap().split(",");
            let dx = it_d.next().unwrap().parse::<i32>().unwrap();
            let dy = it_d.next().unwrap().parse::<i32>().unwrap();
            it.next().unwrap(); // skip "from"
            let id_other = it.next().unwrap().to_string();
            env.insert(id, Offset(id_other, dx, dy));
        }
    }
    let (x, y) = env["SHOVEL"].eval(&env);
    println!(
        "solution for day 7, part 1: {x},{y} (found in {:?})",
        start_time.elapsed()
    );
}

pub fn part2() {
    let start_time = Instant::now();
}

enum Point {
    Constant(i32, i32),
    Between(String, String),
    Offset(String, i32, i32),
}

impl Point {
    fn eval(&self, env: &HashMap<String, Self>) -> (i32, i32) {
        match self {
            Constant(x, y) => (*x, *y),
            Between(id_a, id_b) => {
                let (x1, y1) = env[id_a].eval(env);
                let (x2, y2) = env[id_b].eval(env);
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
            Offset(id, dx, dy) => {
                let (x, y) = env[id].eval(env);
                (x + dx, y + dy)
            }
        }
    }
}
