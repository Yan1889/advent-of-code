use std::{collections::HashSet, fs::read_to_string, time::Instant};

#[allow(dead_code)]
pub fn part1() {
    let start_time = Instant::now();

    let mut set = HashSet::new();
    backtrack1(0, 3, &Operation::get_all(), &mut set);
    let result = set.into_iter().sum::<usize>();

    println!(
        "solution for day 5, part 1: {result} (found in {:?})",
        start_time.elapsed()
    );
}

#[allow(dead_code)]
pub fn part2() {
    let start_time = Instant::now();

    let mut set = HashSet::new();
    backtrack2(0, &Operation::get_all(), &mut set);
    let result = set.into_iter().sum::<usize>();

    println!(
        "solution for day 5, part 2: {result} (found in {:?})",
        start_time.elapsed()
    );
}

fn backtrack1(curr: usize, left: usize, ops: &[Operation], set: &mut HashSet<usize>) {
    set.insert(curr);
    if left > 0 {
        for o in ops {
            backtrack1(o.apply(curr), left - 1, ops, set);
        }
    }
}

fn backtrack2(curr: usize, ops: &[Operation], set: &mut HashSet<usize>) {
    if set.insert(curr) {
        for o in ops {
            backtrack2(o.apply(curr), ops, set);
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}
impl Operation {
    pub fn get_all() -> Vec<Self> {
        read_to_string("input/day5.txt")
            .unwrap()
            .replace("[", "")
            .replace("]", "")
            .split_whitespace()
            .map(Operation::parse)
            .collect()
    }
    pub fn parse(s: &str) -> Self {
        if s == "oct" {
            Self::Octal
        } else if s == "bksp" {
            Self::Backspace
        } else if let Some(a) = s.strip_prefix("*") {
            Self::Multiply(a.parse().unwrap())
        } else if let Some(a) = s.strip_prefix("/") {
            Self::Divide(a.parse().unwrap())
        } else if s.len() == 1 {
            Self::Append(s.parse().unwrap())
        } else {
            Self::Replace(s[..1].parse().unwrap(), s[3..].parse().unwrap())
        }
    }
    pub fn apply(self, x: usize) -> usize {
        let next = match self {
            Self::Append(a) => 10 * x + a,
            Self::Multiply(a) => x * a,
            Self::Divide(a) => x / a,
            Self::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{x:o}").parse().unwrap(),
            Self::Backspace => x / 10,
        };
        if next <= 9999 { next } else { x }
    }
}
