// Day 9: Peaceful Parlor
// Usage: rustc -O day09.rs && ./day09 input.txt

use std::env;
use std::fs;

// Directions: up, right, down, left. Each tile shape is a bitmask of two of them.
const SHAPES: [(u8, u8, u64); 6] = [
    (b'|', 0b0101, 2),
    (b'-', 0b1010, 3),
    (b'F', 0b0110, 5),
    (b'7', 0b1100, 7),
    (b'L', 0b0011, 11),
    (b'J', 0b1001, 13),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Edge {
    Unknown,
    On,
    Off,
}

struct Contradiction;

// What's known about the connections between neighboring tiles. Changes are
// logged so that guesses can be undone.
struct Board {
    width: usize,
    height: usize,
    is_trace: Vec<bool>,
    traces: usize,
    edges: Vec<Edge>,  // tile * 2 is its right edge, tile * 2 + 1 its bottom edge
    ends: Vec<usize>,  // for the end of a path: the tile at its other end
    on: usize,         // number of edges that are On
    single_loop: bool, // also insist that everything is one loop?
    edge_log: Vec<usize>,
    end_log: Vec<(usize, usize)>,
}

impl Board {
    fn new(src: &str) -> Result<Board, Contradiction> {
        let grid: Vec<&[u8]> = src.lines().map(str::as_bytes).collect();
        let (height, width) = (grid.len(), grid[0].len());
        let tiles: Vec<u8> = grid.concat();
        let is_trace: Vec<bool> = tiles.iter().map(|&t| t != b'#').collect();
        let mut board = Board {
            width,
            height,
            traces: is_trace.iter().filter(|&&t| t).count(),
            is_trace,
            edges: vec![Edge::Unknown; tiles.len() * 2],
            ends: (0..tiles.len()).collect(),
            on: 0,
            single_loop: false,
            edge_log: Vec::new(),
            end_log: Vec::new(),
        };
        // Edges that would lead off the board.
        for i in 0..tiles.len() {
            for (dir, edge) in [(1, i * 2), (2, i * 2 + 1)].iter() {
                if board.neighbor(i, *dir).is_none() {
                    board.edges[*edge] = Edge::Off;
                }
            }
        }
        let mut todo: Vec<usize> = (0..tiles.len()).collect();
        for (i, &tile) in tiles.iter().enumerate() {
            let shape = SHAPES.iter().find(|s| s.0 == tile).map(|s| s.1);
            for dir in 0..4 {
                let state = match shape {
                    _ if board.neighbor(i, dir).is_none() || tile == b'#' => Edge::Off,
                    Some(mask) if mask >> dir & 1 == 1 => Edge::On,
                    Some(_) => Edge::Off,
                    None => continue,
                };
                if let Some((edge, _)) = board.neighbor(i, dir) {
                    board.set(edge, state, &mut todo)?;
                }
            }
        }
        board.propagate(todo)?;
        Ok(board)
    }

    // The edge leading in a direction, and the tile on the other side of it.
    fn neighbor(&self, i: usize, dir: usize) -> Option<(usize, usize)> {
        let w = self.width;
        match dir {
            0 => (i >= w).then(|| ((i - w) * 2 + 1, i - w)),
            1 => (i % w + 1 < w).then(|| (i * 2, i + 1)),
            2 => (i / w + 1 < self.height).then(|| (i * 2 + 1, i + w)),
            _ => (i % w > 0).then(|| ((i - 1) * 2, i - 1)),
        }
    }

    fn tiles_of(&self, edge: usize) -> (usize, usize) {
        let a = edge / 2;
        (a, if edge % 2 == 0 { a + 1 } else { a + self.width })
    }

    fn set(&mut self, edge: usize, state: Edge, todo: &mut Vec<usize>) -> Result<(), Contradiction> {
        if self.edges[edge] == state {
            return Ok(());
        }
        if self.edges[edge] != Edge::Unknown {
            return Err(Contradiction);
        }
        let (a, b) = self.tiles_of(edge);
        self.edges[edge] = state;
        self.edge_log.push(edge);
        todo.extend([a, b]);
        if state == Edge::On {
            self.on += 1;
            if self.single_loop {
                self.join(a, b, todo)?;
            }
        }
        Ok(())
    }

    fn set_end(&mut self, tile: usize, end: usize) {
        self.end_log.push((tile, self.ends[tile]));
        self.ends[tile] = end;
    }

    // Two paths just got connected at tiles a and b.
    fn join(&mut self, a: usize, b: usize, todo: &mut Vec<usize>) -> Result<(), Contradiction> {
        if self.degree(a) > 2 || self.degree(b) > 2 {
            return Err(Contradiction);
        }
        let (ea, eb) = (self.ends[a], self.ends[b]);
        if ea == b {
            // Closed a loop: only fine if it contains everything.
            return if self.on == self.traces { Ok(()) } else { Err(Contradiction) };
        }
        self.set_end(ea, eb);
        self.set_end(eb, ea);
        // If the new path's ends are adjacent, connecting them would close a loop.
        if self.on + 1 < self.traces {
            for dir in 0..4 {
                if let Some((edge, n)) = self.neighbor(ea, dir) {
                    if n == eb && self.edges[edge] == Edge::Unknown {
                        self.set(edge, Edge::Off, todo)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn degree(&self, i: usize) -> usize {
        self.count(i, Edge::On)
    }

    fn count(&self, i: usize, state: Edge) -> usize {
        (0..4).filter(|&d| self.neighbor(i, d).map_or(Edge::Off, |(e, _)| self.edges[e]) == state).count()
    }

    // Every trace has exactly two connections; apply that until nothing changes.
    fn propagate(&mut self, mut todo: Vec<usize>) -> Result<(), Contradiction> {
        while let Some(i) = todo.pop() {
            if !self.is_trace[i] {
                continue;
            }
            let (on, off) = (self.count(i, Edge::On), self.count(i, Edge::Off));
            if on > 2 || off > 2 {
                return Err(Contradiction);
            }
            if on + off == 4 || (on < 2 && off < 2) {
                continue;
            }
            let state = if on == 2 { Edge::Off } else { Edge::On };
            for dir in 0..4 {
                if let Some((edge, _)) = self.neighbor(i, dir) {
                    if self.edges[edge] == Edge::Unknown {
                        self.set(edge, state, &mut todo)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn assume(&mut self, edge: usize, state: Edge) -> Result<(), Contradiction> {
        let mut todo = Vec::new();
        self.set(edge, state, &mut todo)?;
        self.propagate(todo)
    }

    fn mark(&self) -> (usize, usize) {
        (self.edge_log.len(), self.end_log.len())
    }

    fn undo(&mut self, mark: (usize, usize)) {
        for edge in self.edge_log.drain(mark.0..) {
            if self.edges[edge] == Edge::On {
                self.on -= 1;
            }
            self.edges[edge] = Edge::Unknown;
        }
        while self.end_log.len() > mark.1 {
            let (tile, end) = self.end_log.pop().unwrap();
            self.ends[tile] = end;
        }
    }

    // Start insisting on a single loop.
    fn require_single_loop(&mut self) -> Result<(), Contradiction> {
        self.single_loop = true;
        let mut todo = Vec::new();
        let on: Vec<usize> = (0..self.edges.len()).filter(|&e| self.edges[e] == Edge::On).collect();
        for &e in &on {
            let (a, b) = self.tiles_of(e);
            self.join(a, b, &mut todo)?;
        }
        self.propagate(todo)
    }

    // Try both states of every unknown edge, keeping whatever is forced. If
    // that gets stuck, guess an edge and recurse.
    fn solve(&mut self) -> Result<(), Contradiction> {
        loop {
            let mut progress = false;
            let mut guess = None;
            for edge in 0..self.edges.len() {
                if self.edges[edge] != Edge::Unknown {
                    continue;
                }
                let mark = self.mark();
                let on_fails = self.assume(edge, Edge::On).is_err();
                self.undo(mark);
                let off_fails = self.assume(edge, Edge::Off).is_err();
                self.undo(mark);
                match (on_fails, off_fails) {
                    (true, true) => return Err(Contradiction),
                    (true, false) => self.assume(edge, Edge::Off)?,
                    (false, true) => self.assume(edge, Edge::On)?,
                    (false, false) => {
                        guess = Some(edge);
                        continue;
                    }
                }
                progress = true;
            }
            if progress {
                continue;
            }
            let Some(edge) = guess else { return Ok(()) };
            let mark = self.mark();
            if self.assume(edge, Edge::On).and_then(|()| self.solve()).is_ok() {
                return Ok(());
            }
            self.undo(mark);
            self.assume(edge, Edge::Off)?;
        }
    }

    // Total print time of every trace whose shape is known.
    fn print_time(&self) -> u64 {
        (0..self.is_trace.len())
            .filter(|&i| self.is_trace[i] && self.degree(i) == 2)
            .map(|i| {
                let on = |d: usize| self.neighbor(i, d).is_some_and(|(e, _)| self.edges[e] == Edge::On);
                let mask = (0..4).map(|d| (on(d) as u8) << d).sum::<u8>();
                let cost = SHAPES.iter().find(|s| s.1 == mask).unwrap().2;
                cost * (1 + i / self.width + i % self.width * 1000) as u64
            })
            .sum()
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");

    let Ok(mut board) = Board::new(&src) else { panic!("impossible board") };
    println!("Part 1: {}", board.print_time());

    match board.require_single_loop().and_then(|()| board.solve()) {
        Ok(()) => println!("Part 2: {}", board.print_time()),
        Err(Contradiction) => println!("Part 2: no single loop exists"),
    }
}
