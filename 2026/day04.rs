// Day 4: Perilous Pier
// Usage: rustc -O day04.rs && ./day04 input.txt

use std::env;
use std::fs;

// Does repeating some sequence of `period` colors produce this barcode?
fn repeats(code: &[u8], period: usize) -> bool {
    let mut unit = vec![b'?'; period];
    code.iter().enumerate().all(|(i, &c)| {
        let slot = &mut unit[i % period];
        if *slot == b'?' {
            *slot = c;
        }
        c == b'?' || *slot == c
    })
}

fn shortest(code: &str) -> usize {
    (1..=code.len()).find(|&p| repeats(code.as_bytes(), p)).unwrap_or(0)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");

    println!("Part 1: {}", src.split_whitespace().map(shortest).sum::<usize>());

    let joined: String = src.split_whitespace().collect();
    println!("Part 2: {}", shortest(&joined));
}
