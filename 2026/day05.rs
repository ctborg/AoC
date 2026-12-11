// Day 5: Rhythmic Factory
// Usage: rustc -O day05.rs && ./day05 input.txt

use std::collections::HashSet;
use std::env;
use std::fs;

enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, n: u128) -> u128 {
        match self {
            Button::Append(a) => format!("{n}{a}").parse().unwrap(),
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Replace(a, b) => n.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Bksp => n / 10,
        }
    }
}

fn parse(src: &str) -> Vec<Button> {
    src.split_whitespace()
        .map(|token| {
            let b = token.trim_matches(['[', ']']);
            if b == "oct" {
                Button::Oct
            } else if b == "bksp" {
                Button::Bksp
            } else if let Some(a) = b.strip_prefix('*') {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = b.strip_prefix('/') {
                Button::Div(a.parse().unwrap())
            } else if let Some((a, b)) = b.split_once("->") {
                Button::Replace(a.into(), b.into())
            } else {
                Button::Append(b.into())
            }
        })
        .collect()
}

// Sum of all values reachable from 0 within `presses`, never exceeding `max`.
fn reachable_sum(buttons: &[Button], presses: usize, max: u128) -> u128 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &n in &frontier {
            for b in buttons {
                let m = b.press(n);
                if m <= max && seen.insert(m) {
                    next.push(m);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    seen.iter().sum()
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let buttons = parse(&src);

    println!("Part 1: {}", reachable_sum(&buttons, 3, u128::MAX));
    println!("Part 2: {}", reachable_sum(&buttons, usize::MAX, 9999));
}
