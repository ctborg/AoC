// Day 10: Icy Expanse
// Usage: rustc -O day10.rs && ./day10 input.txt

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::env;
use std::fs;

struct Region {
    open: Vec<bool>,
    shelter: Vec<bool>,
    robots: Vec<u16>, // sorted tile indices
    steps: [isize; 4],
}

fn parse(src: &str) -> Vec<Region> {
    src.replace('\r', "")
        .split("\n\n")
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            let width = s.trim().lines().next().unwrap().len();
            // The whole region is walled in, so steps never leave the map.
            let tiles: Vec<u8> = s.trim().bytes().filter(|&b| b != b'\n').collect();
            Region {
                open: tiles.iter().map(|&t| t != b'#').collect(),
                shelter: tiles.iter().map(|&t| t == b'S').collect(),
                robots: (0..tiles.len()).filter(|&i| tiles[i] == b'@').map(|i| i as u16).collect(),
                steps: [-(width as isize), -1, 1, width as isize],
            }
        })
        .collect()
}

// The positions a set of robots can get into: where each of the four moves leads
// from each state, and how many moves it takes to get them all into shelters.
struct Machine {
    moves: Vec<[u32; 4]>,
    dist: Vec<u32>,
}

impl Region {
    fn distances(&self, from: u16) -> Vec<Option<usize>> {
        let mut dist = vec![None; self.open.len()];
        dist[from as usize] = Some(0);
        let mut queue = VecDeque::from([from as usize]);
        while let Some(i) = queue.pop_front() {
            for step in self.steps {
                let n = i.wrapping_add_signed(step);
                if self.open[n] && dist[n].is_none() {
                    dist[n] = dist[i].map(|d: usize| d + 1);
                    queue.push_back(n);
                }
            }
        }
        dist
    }

    // Part 1: cheapest assignment of robots to distinct shelters. Robots are
    // interchangeable, so ones in each other's way can just swap destinations.
    fn individual(&self) -> Option<usize> {
        let shelters: Vec<usize> = (0..self.shelter.len()).filter(|&i| self.shelter[i]).collect();
        // best[set of used shelters] = cost for the robots handled so far
        let mut best = vec![None; 1 << shelters.len()];
        best[0] = Some(0);
        for &robot in &self.robots {
            let dist = self.distances(robot);
            let mut next: Vec<Option<usize>> = vec![None; best.len()];
            for (used, cost) in best.iter().enumerate() {
                let Some(cost) = cost else { continue };
                for (s, &tile) in shelters.iter().enumerate() {
                    let Some(d) = dist[tile] else { continue };
                    if used >> s & 1 == 0 {
                        let slot = &mut next[used | 1 << s];
                        *slot = Some(slot.map_or(cost + d, |c| c.min(cost + d)));
                    }
                }
            }
            best = next;
        }
        best.into_iter().flatten().min()
    }

    // Move every robot that can move. Handles the frontmost robots first, so
    // that a line of robots moves (or is blocked) together.
    fn broadcast(&self, robots: &[u16], step: isize) -> Box<[u16]> {
        let mut out: Vec<u16> = Vec::with_capacity(robots.len());
        let mut advance = |&r: &u16| {
            let to = (r as usize).wrapping_add_signed(step);
            let ok = self.open[to] && !out.contains(&(to as u16));
            out.push(if ok { to as u16 } else { r });
        };
        if step > 0 {
            robots.iter().rev().for_each(&mut advance);
        } else {
            robots.iter().for_each(&mut advance);
        }
        out.sort_unstable();
        out.into()
    }

    // Robots that can reach each other, grouped together. Groups can't interact.
    fn groups(&self) -> Vec<Vec<u16>> {
        let mut groups: Vec<Vec<u16>> = Vec::new();
        for &robot in &self.robots {
            let dist = self.distances(robot);
            match groups.iter_mut().find(|g| dist[g[0] as usize].is_some()) {
                Some(group) => group.push(robot),
                None => groups.push(vec![robot]),
            }
        }
        groups
    }

    // Explore everything a group can do, ignoring all the other robots.
    fn explore(&self, start: &[u16]) -> Machine {
        let start: Box<[u16]> = start.into();
        let mut ids = HashMap::from([(start.clone(), 0)]);
        let mut states = vec![start];
        let mut moves: Vec<[u32; 4]> = Vec::new();
        while moves.len() < states.len() {
            let mut next = [0; 4];
            for (d, &step) in self.steps.iter().enumerate() {
                let moved = self.broadcast(&states[moves.len()], step);
                let id = states.len() as u32;
                next[d] = *ids.entry(moved).or_insert_with_key(|k| {
                    states.push(k.clone());
                    id
                });
            }
            moves.push(next);
        }

        // Search backwards from the goals for the distance from each state.
        let mut reverse = vec![Vec::new(); states.len()];
        for (from, next) in moves.iter().enumerate() {
            for &to in next {
                reverse[to as usize].push(from as u32);
            }
        }
        let mut dist = vec![u32::MAX; states.len()];
        let mut queue = VecDeque::new();
        for (id, state) in states.iter().enumerate() {
            if state.iter().all(|&r| self.shelter[r as usize]) {
                dist[id] = 0;
                queue.push_back(id as u32);
            }
        }
        while let Some(to) = queue.pop_front() {
            for &from in &reverse[to as usize] {
                if dist[from as usize] == u32::MAX {
                    dist[from as usize] = dist[to as usize] + 1;
                    queue.push_back(from);
                }
            }
        }
        Machine { moves, dist }
    }

    // Part 2: searching over all robots at once is too slow when there are many
    // of them. So, solve small sets of robots exactly, and then use those
    // distances as the lower bound in an A* search over the sets.
    fn broadcasts(&self) -> Option<u32> {
        const MAX_STATES: usize = 500_000;
        let mut sets: Vec<(usize, Vec<u16>)> = Vec::new();
        for group in self.groups() {
            let cells = self.distances(group[0]).iter().flatten().count();
            let size = cells.saturating_pow(group.len() as u32);
            match sets.last_mut() {
                Some((total, set)) if total.saturating_mul(size) <= MAX_STATES => {
                    *total *= size;
                    set.extend(group);
                    set.sort_unstable();
                }
                _ => sets.push((size, group)),
            }
        }
        let machines: Vec<Machine> = sets.iter().map(|(_, set)| self.explore(set)).collect();
        let bound = |state: &[u32]| {
            state.iter().zip(&machines).map(|(&id, m)| m.dist[id as usize]).max().unwrap()
        };

        // Every move costs 1, so states can be bucketed by estimated total.
        let start: Box<[u32]> = vec![0; machines.len()].into();
        let estimate = bound(&start);
        if estimate == u32::MAX {
            return None;
        }
        let mut best = HashMap::from([(start.clone(), 0)]);
        let mut buckets = BTreeMap::from([(estimate, vec![(0, start)])]);
        while let Some(mut entry) = buckets.first_entry() {
            let Some((cost, state)) = entry.get_mut().pop() else {
                entry.remove();
                continue;
            };
            if best[&state] < cost {
                continue;
            }
            if bound(&state) == 0 {
                return Some(cost);
            }
            for d in 0..4 {
                let next: Box<[u32]> =
                    state.iter().zip(&machines).map(|(&id, m)| m.moves[id as usize][d]).collect();
                let h = bound(&next);
                if h != u32::MAX && best.get(&next).map_or(true, |&c| cost + 1 < c) {
                    best.insert(next.clone(), cost + 1);
                    buckets.entry(cost + 1 + h).or_default().push((cost + 1, next));
                }
            }
        }
        None
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let src = fs::read_to_string(&path).expect("couldn't read input");
    let regions = parse(&src);

    let part1: usize = regions.iter().map(|r| r.individual().expect("unreachable shelter")).product();
    println!("Part 1: {part1}");

    let part2: u64 = regions.iter().map(|r| u64::from(r.broadcasts().expect("no solution"))).product();
    println!("Part 2: {part2}");
}
