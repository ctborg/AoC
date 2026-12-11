// Day 3: Foggy Forest
// Usage: rustc -O day03.rs && ./day03 input.txt

use std::env;
use std::fs;

// Every square has exactly one side (dx, dy) with dx > 0 and dy >= 0, so trying
// each such side from each tree counts each square once. Returns the number of
// grid-aligned squares (dy == 0) and the number of squares at any rotation.
fn count_squares(src: &str) -> (usize, usize) {
    let grid: Vec<&[u8]> = src.lines().map(str::as_bytes).collect();
    let tree = |x: i32, y: i32| {
        x >= 0 && y >= 0 && grid.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&b'#')
    };
    let trees: Vec<(i32, i32)> = (0..grid.len())
        .flat_map(|y| (0..grid[y].len()).map(move |x| (x as i32, y as i32)))
        .filter(|&(x, y)| tree(x, y))
        .collect();

    let (mut aligned, mut all) = (0, 0);
    for &(x, y) in &trees {
        for &(x2, y2) in &trees {
            let (dx, dy) = (x2 - x, y2 - y);
            // Turn the side 90 degrees to find the other two corners.
            if dx > 0 && dy >= 0 && tree(x - dy, y + dx) && tree(x2 - dy, y2 + dx) {
                all += 1;
                aligned += (dy == 0) as usize;
            }
        }
    }
    (aligned, all)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");

    let (aligned, all) = count_squares(&src);
    println!("Part 1: {aligned}");
    println!("Part 2: {all}");
}
