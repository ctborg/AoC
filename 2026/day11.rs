// Day 11: Sprawling Warehouse
// Usage: rustc -O day11.rs && ./day11 input.txt

use std::env;
use std::fs;

#[derive(Clone, Copy)]
enum Op {
    Add(i128), // acc = acc + k
    Sub(i128), // acc = k - acc
}

#[derive(Clone, Copy)]
enum Cond {
    Always,
    Lt(i128), // if acc < y
    Gt(i128), // if acc > y
}

impl Cond {
    fn holds(self, acc: i128) -> bool {
        match self {
            Cond::Always => true,
            Cond::Lt(y) => acc < y,
            Cond::Gt(y) => acc > y,
        }
    }
}

fn parse(src: &str) -> Vec<(Op, Cond)> {
    src.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let rhs = line.strip_prefix("acc = ").expect("line must start with 'acc = '");
            let (expr, cond) = match rhs.split_once(" if acc ") {
                Some((e, c)) => {
                    let (cmp, y) = c.split_once(' ').unwrap();
                    let y: i128 = y.parse().unwrap();
                    (e, if cmp == "<" { Cond::Lt(y) } else { Cond::Gt(y) })
                }
                None => (rhs, Cond::Always),
            };
            let op = if let Some(k) = expr.strip_prefix("acc + ") {
                Op::Add(k.parse().unwrap())
            } else {
                let k = expr.strip_suffix(" - acc").unwrap();
                Op::Sub(k.parse().unwrap())
            };
            (op, cond)
        })
        .collect()
}

// Part 1: just run the program forwards.
fn run(prog: &[(Op, Cond)], mut acc: i128) -> i128 {
    for &(op, cond) in prog {
        if cond.holds(acc) {
            acc = match op {
                Op::Add(k) => acc + k,
                Op::Sub(k) => k - acc,
            };
        }
    }
    acc
}

// Part 2: walk backwards, tracking the set of possible values as
// inclusive integer ranges [lo, hi].
type Ranges = Vec<(i128, i128)>;

const INF: i128 = 1 << 100; // stands in for "unbounded"

// Sort, then join ranges that overlap or touch (integers, so hi+1 == lo touches).
fn merge(mut v: Ranges) -> Ranges {
    v.sort_unstable();
    let mut out: Ranges = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

// Keep only the parts of each range that fall inside [lo, hi].
fn clip(v: &Ranges, lo: i128, hi: i128) -> Ranges {
    v.iter()
        .filter_map(|&(a, b)| {
            let (a, b) = (a.max(lo), b.min(hi));
            (a <= b).then_some((a, b))
        })
        .collect()
}

fn preimage_count(prog: &[(Op, Cond)], target: i128) -> (usize, i128) {
    let mut set: Ranges = vec![(target, target)];

    for &(op, cond) in prog.iter().rev() {
        // Undo the operation on every range.
        let undone: Ranges = set
            .iter()
            .map(|&(a, b)| match op {
                Op::Add(k) => (a - k, b - k),
                Op::Sub(k) => (k - b, k - a), // a flip reverses the endpoints
            })
            .collect();

        set = match cond {
            Cond::Always => merge(undone),
            Cond::Lt(y) => {
                // Ran: input was < y.  Skipped: input was >= y and passed through unchanged.
                let mut v = clip(&undone, -INF, y - 1);
                v.extend(clip(&set, y, INF));
                merge(v)
            }
            Cond::Gt(y) => {
                // Ran: input was > y.  Skipped: input was <= y and passed through unchanged.
                let mut v = clip(&undone, y + 1, INF);
                v.extend(clip(&set, -INF, y));
                merge(v)
            }
        };
    }

    let total = set.iter().map(|&(a, b)| b - a + 1).sum();
    (set.len(), total)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let prog = parse(&src);

    println!("Part 1: {}", run(&prog, 2026));

    let (ranges, total) = preimage_count(&prog, 2026);
    println!("Part 2: {total}  ({ranges} ranges)");
}
