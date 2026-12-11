// Day 1: Dusty Shed
// Usage: rustc -O day01.rs && ./day01 input.txt

use std::collections::HashMap;
use std::env;
use std::fs;

// IDs ordered from least to most common.
fn by_frequency(src: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in src.split_whitespace() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }
    let mut ids: Vec<u64> = counts.keys().copied().collect();
    ids.sort_unstable_by_key(|id| (counts[id], *id));
    ids
}

fn solve(src: &str) -> (u64, u64) {
    let ids = by_frequency(src);
    let most = ids.iter().rev().take(3).product();
    let least = ids.iter().take(3).product();
    (most, least)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");

    let (most, least) = solve(&src);
    println!("Part 1: {most}");
    println!("Part 2: {least}");
}
