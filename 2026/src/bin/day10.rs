use std::{cmp::Ordering, collections::{BTreeSet, BinaryHeap, HashMap, VecDeque}};

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

fn parse(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut areas = vec![];

    for area in input.split("\n\n").filter(|a| !a.is_empty()) {
        areas.push(
            area.split("\n").filter(|l| !l.is_empty()).map(|l| l.chars().collect())
            .collect())
    }

    areas
}

fn solve_one_robot(grid: &[Vec<char>], start: (usize, usize)) -> u64 {
    let mut visited = BTreeSet::new();
    let mut workset = VecDeque::new();

    workset.push_back((start, 0));

    while let Some((next, steps)) = workset.pop_front() {
        if visited.contains(&next) {
            continue;
        }
        
        visited.insert(next);

        if grid[next.1][next.0] == 'S' {
            return steps;
        }

        if grid[next.1][next.0] == '#' {
            continue;
        }

        workset.push_back(((next.0, next.1-1), steps+1));
        workset.push_back(((next.0+1, next.1), steps+1));
        workset.push_back(((next.0, next.1+1), steps+1));
        workset.push_back(((next.0-1, next.1), steps+1));
    }
    unreachable!()
}

fn part1(input: &str) -> String {
    let grids = parse(input);

    let mut result: u64 = 1;
    for grid in grids {
        let mut robots = vec![];
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '@' {
                    robots.push((x,y));
                }
            }
        }

        let mut score = 0;
        for robot in robots {
            score += solve_one_robot(&grid, robot);
        }
        result *= score;
    }

    result.to_string()
}

#[derive(Clone, Eq, PartialEq)]
struct State {
    f: u64,
    g: u64,
    position: Vec<(usize, usize)>,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.f.cmp(&self.f)
            .then_with(|| self.g.cmp(&other.g))
            .then_with(|| self.position.cmp(&other.position))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn part2(input: &str) -> String {
    let grids = parse(input);

    let mut result: u64 = 1;
    for grid in grids {
        let mut robots = vec![];
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '@' {
                    robots.push((x,y));
                }
            }
        }

        
        // dist[node] = current shortest distance from `start` to `node`
        let mut dist: HashMap<Vec<(usize, usize)>, u64> = HashMap::new();

        let mut heap = BinaryHeap::new();

        let mut robot_dist: HashMap<(usize, usize), u64> = HashMap::new();

        // We're at `start`, with a zero cost
        dist.insert(robots.clone(), 0);
        heap.push(State { f: 0, g: 0, position: robots });

        // Examine the frontier with lower cost nodes first (min-heap)
        while let Some(State { g, position, .. }) = heap.pop() {
            // Alternatively we could have continued to find all shortest paths
            if position.iter().all(|p| grid[p.1][p.0] == 'S') {
                result *= g;
                break;
            }

            // Important as we may have already found a better way
            if g > dist[&position] { continue; }

            let mut neighbors = vec![];

            for dir in [(-1i32, 0), (1, 0), (0, 1), (0, -1i32)] {
                let mut neighbor = vec![];
                for r in &position {
                    let pos = ((r.0 as i32 + dir.0) as usize, (r.1 as i32 + dir.1) as usize);
                    if grid[pos.1][pos.0] == '#' {
                        neighbor.push(*r);
                    } else {
                        neighbor.push(pos);
                    }
                }
                neighbors.push(neighbor);
            }

            // For each node we can reach, see if we can find a way with
            // a lower cost going through this node
            for edge in neighbors {
                let ng = g + 1;
                if dist.get(&edge).is_some_and(|&d| d <= ng) {
                    continue;
                }
                let heuristic = edge.iter()
                    .map(|p| {
                        if let Some(d) = robot_dist.get(p) {
                            *d
                        } else {
                            let dist = solve_one_robot(&grid, *p);
                            robot_dist.insert(*p, dist);
                            dist
                        }
                    })
                    .max().unwrap();
                // Relaxation, we have now found a better way
                dist.insert(edge.clone(), ng);
                heap.push(State { f: ng + heuristic, g: ng, position: edge });
            }
        }
    }

    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day10_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "48384");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO), (21*16*34).to_string());
    }
}
