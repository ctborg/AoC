// Day 2: Fulminating Farmland
// Usage: rustc -O day02.rs && ./day02 input.txt

use std::env;
use std::fs;

const COLORS: &str = "roygbv";

fn parse(src: &str) -> Vec<usize> {
    src.trim().chars().map(|c| COLORS.find(c).expect("unknown color")).collect()
}

// Part 1: follow the program, always moving at least one waypoint.
fn distance(prog: &[usize]) -> usize {
    let mut pos = 0;
    let mut total = 0;
    for &c in prog {
        total += (c + 5 - pos) % 6 + 1;
        pos = c;
    }
    total
}

// Part 2: greedily pick the furthest color that still has instructions left.
fn greedy_distance(prog: &[usize]) -> usize {
    let mut left = [0usize; 6];
    for &c in prog {
        left[c] += 1;
    }
    let mut pos = 0;
    let mut total = 0;
    for _ in prog {
        let step = (1..=6).rev().find(|s| left[(pos + s) % 6] > 0).unwrap();
        pos = (pos + step) % 6;
        left[pos] -= 1;
        total += step;
    }
    total
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let prog = parse(&src);

    println!("Part 1: {}", distance(&prog));
    println!("Part 2: {}", greedy_distance(&prog));
}
