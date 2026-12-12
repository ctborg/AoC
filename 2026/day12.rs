// Advent of Code 2026, Day 12, Part 1 — recursive workshop rooms.
//
// Idea: every room, however deeply expanded, behaves like a box with four
// doors (one in the middle of each wall). So we only ever need a "cheat
// sheet" per room: the shortest distance between each pair of its doors.
// Level 0 comes from BFS inside the small maze; each higher level is a
// Dijkstra over a 19x19 grid of the previous level's cheat sheets.
//
// Usage: rustc -O day12.rs && ./day12 input.txt

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::fs;

const N: usize = 19; // rooms are N x N, both as mazes and as grids of names
const MID: usize = N / 2;
const INF: u64 = u64::MAX;
const EXPANSIONS: usize = 8;

// Door indices: north, east, south, west.
const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;

/// Cheat sheet: dist[a][b] = steps from door a to door b (INF if unreachable).
type Sheet = [[u64; 4]; 4];

struct Room {
    grid: Vec<Vec<usize>>, // recursive mode: indices of sub-rooms
    maze: Vec<Vec<bool>>,  // mundane mode: true = open floor
}

/// Cell coordinates of each door in a mundane maze.
fn door_cell(door: usize) -> (usize, usize) {
    match door {
        NORTH => (0, MID),
        EAST => (MID, N - 1),
        SOUTH => (N - 1, MID),
        _ => (MID, 0),
    }
}

fn parse(text: &str) -> (Vec<Room>, HashMap<char, usize>) {
    // First pass: collect name, grid lines and maze lines as raw strings.
    let mut raw: Vec<(char, Vec<&str>, Vec<&str>)> = Vec::new();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    while let Some(line) = lines.next() {
        let name = line
            .strip_prefix("Room \"")
            .and_then(|s| s.chars().next())
            .expect("expected a Room header");
        let grid: Vec<&str> = lines.by_ref().take(N).collect();
        let maze: Vec<&str> = lines.by_ref().take(N).collect();
        raw.push((name, grid, maze));
    }

    let index: HashMap<char, usize> =
        raw.iter().enumerate().map(|(i, (name, _, _))| (*name, i)).collect();

    let rooms = raw
        .into_iter()
        .map(|(_, grid, maze)| Room {
            grid: grid
                .iter()
                .map(|row| row.chars().map(|c| index[&c]).collect())
                .collect(),
            maze: maze
                .iter()
                .map(|row| row.chars().map(|c| c == '.').collect())
                .collect(),
        })
        .collect();

    (rooms, index)
}

/// Level 0: BFS inside one small maze from each door to every other door.
fn mundane_sheet(maze: &[Vec<bool>]) -> Sheet {
    let mut sheet = [[INF; 4]; 4];
    for from in 0..4 {
        let mut dist = vec![vec![INF; N]; N];
        let (sr, sc) = door_cell(from);
        dist[sr][sc] = 0;
        let mut queue = VecDeque::from([(sr, sc)]);
        while let Some((r, c)) = queue.pop_front() {
            let neighbours = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];
            for (nr, nc) in neighbours {
                if nr < N && nc < N && maze[nr][nc] && dist[nr][nc] == INF {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        for to in 0..4 {
            let (tr, tc) = door_cell(to);
            sheet[from][to] = dist[tr][tc];
        }
    }
    sheet
}

/// Higher levels: Dijkstra over the 19x19 grid of sub-rooms, where each node
/// is (row, col, door) and the edges are either "cross this sub-room" (cost
/// from its cheat sheet) or "step through a doorway" (cost 1).
fn recursive_sheet(grid: &[Vec<usize>], prev: &[Sheet]) -> Sheet {
    let node = |r: usize, c: usize, d: usize| (r * N + c) * 4 + d;

    // The big room's own doors are the outer doors of its middle edge rooms.
    let outer = [
        node(0, MID, NORTH),
        node(MID, N - 1, EAST),
        node(N - 1, MID, SOUTH),
        node(MID, 0, WEST),
    ];

    let mut sheet = [[INF; 4]; 4];
    for from in 0..4 {
        let mut dist = vec![INF; N * N * 4];
        let mut heap = BinaryHeap::new();
        dist[outer[from]] = 0;
        heap.push(Reverse((0u64, outer[from])));

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            let (cell, door) = (u / 4, u % 4);
            let (r, c) = (cell / N, cell % N);
            let mut relax = |v: usize, w: u64, heap: &mut BinaryHeap<_>| {
                if d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((d + w, v)));
                }
            };

            // Cross the sub-room to one of its other doors.
            let sub = &prev[grid[r][c]];
            for other in 0..4 {
                if other != door && sub[door][other] != INF {
                    relax(node(r, c, other), sub[door][other], &mut heap);
                }
            }

            // Step through this door into the neighbouring sub-room.
            match door {
                NORTH if r > 0 => relax(node(r - 1, c, SOUTH), 1, &mut heap),
                SOUTH if r < N - 1 => relax(node(r + 1, c, NORTH), 1, &mut heap),
                WEST if c > 0 => relax(node(r, c - 1, EAST), 1, &mut heap),
                EAST if c < N - 1 => relax(node(r, c + 1, WEST), 1, &mut heap),
                _ => {}
            }
        }

        for to in 0..4 {
            sheet[from][to] = dist[outer[to]];
        }
    }
    sheet
}

fn main() {
    let path = env::args().nth(1).expect("usage: day12 <input.txt>");
    let text = fs::read_to_string(path).expect("could not read input");
    let (rooms, index) = parse(&text);

    // Level 0: the plain mazes.
    let mut sheets: Vec<Sheet> = rooms.iter().map(|r| mundane_sheet(&r.maze)).collect();

    // T's grid deployed mundane is level 1; each expansion adds one more.
    for _level in 1..=EXPANSIONS + 1 {
        sheets = rooms
            .iter()
            .map(|r| recursive_sheet(&r.grid, &sheets))
            .collect();
    }

    let t = index[&'T'];
    println!("{}", sheets[t][WEST][EAST]);
}
