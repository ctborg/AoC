// Day 8: Word Pass
// Usage: rustc -O day08.rs && ./day08 input.txt

use std::env;
use std::fs;

fn parse(src: &str) -> (&str, u64, u64) {
    let mut values = src.lines().filter_map(|l| l.split_once(": ")).map(|(_, v)| v.trim());
    let mut next = || values.next().expect("missing parameter");
    (next(), next().parse().unwrap(), next().parse().unwrap())
}

// The letter at a 1-based position. Step n appends n letters, the j-th of which
// is a copy of position 2n - j, so keep tracing back until we land in the seed.
fn letter(seed: &str, mut pos: u64) -> char {
    let len = seed.len() as u64;
    while pos > len {
        let offset = pos - len; // 1-based position among the appended letters

        // Find the step n that wrote it: n(n-1)/2 < offset <= n(n+1)/2.
        let mut n = ((2 * offset) as f64).sqrt() as u64;
        while n * (n + 1) / 2 < offset {
            n += 1;
        }
        while n * (n - 1) / 2 >= offset {
            n -= 1;
        }
        let j = offset - n * (n - 1) / 2;
        pos = 2 * n - j;
    }
    seed.as_bytes()[pos as usize - 1] as char
}

fn password(seed: &str, start: u64, len: u64) -> String {
    (start..start + len).map(|pos| letter(seed, pos)).collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let (seed, start, len) = parse(&src);

    println!("Part 1: {}", password(seed, start, len));
    println!("Part 2: {}", password(seed, start + 100_000_000_000_000, len));
}
