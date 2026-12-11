// Day 7: Lava Flows
// Usage: rustc -O day07.rs && ./day07 input.txt
//
// Every line is a linear equation in the unknown locations. Some locations
// can't be found one line at a time, so solve the whole system at once, using
// arithmetic modulo a big prime to stay exact even when halves show up midway.

use std::collections::HashMap;
use std::env;
use std::fs;

const P: u64 = (1 << 61) - 1;

fn mul(a: u64, b: u64) -> u64 {
    (a as u128 * b as u128 % P as u128) as u64
}

fn sub(a: u64, b: u64) -> u64 {
    (a + P - b) % P
}

fn inverse(a: u64) -> u64 {
    // Fermat: a^(P-2) = 1/a (mod P)
    let (mut base, mut exp, mut out) = (a, P - 2, 1);
    while exp > 0 {
        if exp & 1 == 1 {
            out = mul(out, base);
        }
        base = mul(base, base);
        exp >>= 1;
    }
    out
}

fn to_mod(n: i64) -> u64 {
    n.rem_euclid(P as i64) as u64
}

fn from_mod(n: u64) -> i64 {
    if n > P / 2 { n as i64 - P as i64 } else { n as i64 }
}

fn point(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

// Parse a line into terms that sum to a constant, e.g. "Y is -2,+8 from X"
// becomes 1*Y + -1*X = (-2, 8).
fn equation(line: &str) -> (Vec<(&str, i64)>, (i64, i64)) {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words[..] {
        [a, "is", "at", p] => (vec![(a, 1)], point(p)),
        [a, "is", d, "from", b] => (vec![(a, 1), (b, -1)], point(d)),
        [mid, "is", "between", a, "and", b] => (vec![(mid, 2), (a, -1), (b, -1)], (0, 0)),
        _ => panic!("bad line: {}", line),
    }
}

// All locations that the instructions pin down.
fn locate(src: &str) -> HashMap<&str, (i64, i64)> {
    let equations: Vec<_> = src.lines().filter(|l| !l.is_empty()).map(equation).collect();
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (terms, _) in &equations {
        for &(name, _) in terms {
            let next = index.len();
            index.entry(name).or_insert(next);
        }
    }

    // One row per equation: a coefficient per name, then the x and y constants.
    let n = index.len();
    let mut rows: Vec<Vec<u64>> = Vec::new();
    for (terms, (x, y)) in &equations {
        let mut row = vec![0; n + 2];
        for (name, k) in terms {
            let cell = &mut row[index[name]];
            *cell = (*cell + to_mod(*k)) % P;
        }
        row[n] = to_mod(*x);
        row[n + 1] = to_mod(*y);
        rows.push(row);
    }

    // Gauss-Jordan elimination.
    let mut pivots: Vec<(usize, usize)> = Vec::new(); // (row, column)
    for col in 0..n {
        let top = pivots.len();
        let Some(found) = (top..rows.len()).find(|&r| rows[r][col] != 0) else { continue };
        rows.swap(top, found);
        let inv = inverse(rows[top][col]);
        for v in &mut rows[top] {
            *v = mul(*v, inv);
        }
        let pivot = rows[top].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let k = row[col];
            if r != top && k != 0 {
                for (v, &p) in row.iter_mut().zip(&pivot) {
                    if p != 0 {
                        *v = sub(*v, mul(k, p));
                    }
                }
            }
        }
        pivots.push((top, col));
    }

    // A name is pinned down if its row doesn't involve any other name.
    let row_of: HashMap<usize, usize> = pivots.into_iter().map(|(r, c)| (c, r)).collect();
    index
        .into_iter()
        .filter_map(|(name, col)| {
            let row = &rows[*row_of.get(&col)?];
            let alone = row[..n].iter().filter(|&&v| v != 0).count() == 1;
            alone.then(|| (name, (from_mod(row[n]), from_mod(row[n + 1]))))
        })
        .collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let known = locate(&src);

    for (part, name) in [(1, "SHOVEL"), (2, "X")].iter() {
        match known.get(name) {
            Some((x, y)) => println!("Part {part}: {x},{y}"),
            None => println!("Part {part}: couldn't locate {name}"),
        }
    }
}
