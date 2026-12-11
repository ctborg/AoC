// Day 6: Obscured Airfield
// Usage: rustc -O day06.rs && ./day06 input.txt

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

type Graph = HashMap<u32, HashSet<u32>>;

fn parse(src: &str) -> Graph {
    let mut graph = Graph::new();
    for line in src.lines().filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once('-').unwrap();
        let a: u32 = a.parse().unwrap();
        for b in rest.split(',').map(|b| b.parse().unwrap()) {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    graph
}

// Lay the lights out as rows. Orientation is arbitrary. Assumes at least 3x3.
fn untangle(graph: &Graph) -> Vec<Vec<u32>> {
    let corner = *graph.keys().find(|id| graph[id].len() == 2).expect("no corner");
    let mut placed = HashSet::from([corner]);

    // First row: follow the border (lights with < 4 wires) to the next corner.
    let mut row = vec![corner];
    while row.len() == 1 || graph[row.last().unwrap()].len() != 2 {
        let next = *graph[row.last().unwrap()]
            .iter()
            .find(|id| graph[id].len() < 4 && !placed.contains(id))
            .unwrap();
        placed.insert(next);
        row.push(next);
    }

    // Each later row: the one unplaced neighbor of every light in the row above.
    let mut rows = vec![row];
    while rows.len() < rows[0].len() {
        let mut row = Vec::new();
        for id in rows.last().unwrap() {
            let next = *graph[id].iter().find(|n| !placed.contains(n)).unwrap();
            row.push(next);
        }
        placed.extend(&row);
        rows.push(row);
    }
    rows
}

type Point = (i32, i32);

// Coordinates of `target` once lights 1, 2 and 3 are at the given anchors.
fn locate(rows: &[Vec<u32>], anchors: [Point; 3], target: u32) -> Option<Point> {
    let pos: HashMap<u32, Point> = rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, &id)| (id, (x as i32, y as i32))))
        .collect();

    for turn in 0..8 {
        let orient = |(x, y): Point| {
            let (x, y) = if turn & 1 == 0 { (x, y) } else { (y, x) };
            (if turn & 2 == 0 { x } else { -x }, if turn & 4 == 0 { y } else { -y })
        };
        let origin = orient(pos[&1]);
        let place = |id: u32| {
            let (x, y) = orient(pos[&id]);
            (x - origin.0 + anchors[0].0, y - origin.1 + anchors[0].1)
        };
        if place(2) == anchors[1] && place(3) == anchors[2] {
            return Some(place(target));
        }
    }
    None
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let rows = untangle(&parse(&src));

    let mid = rows.len() / 2;
    println!("Part 1: {}", rows[mid][mid]);

    let (x, y) = locate(&rows, [(47, 30), (29, 59), (56, 35)], 2026).expect("anchors don't fit");
    println!("Part 2: {x},{y}");
}
