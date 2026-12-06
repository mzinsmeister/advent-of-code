use std::{collections::{BTreeMap, BTreeSet}, f32::consts::E};

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2_prod)
}

fn part2_prod(input: &str) -> String {
    part2(input, [(47,30), (29,59), (56,35)], 2026)
}

fn parse_input(input: &str) -> BTreeMap<usize, BTreeSet<usize>> {
    let mut edges: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();

    for line in input.split("\n").filter(|l| !l.is_empty()) {
        let (left, right) = line.split_once("-").unwrap();
        let left: usize = left.parse().unwrap();
        let right: Vec<usize> = right.split(",").map(|e| e.parse().unwrap()).collect();

        edges.entry(left).or_insert_with(|| BTreeSet::new()).extend(right.iter());
        for e in right {
            edges.entry(e).or_insert_with(|| BTreeSet::new()).insert(left);
        }
    }

    edges
}

fn part1(input: &str) -> String {
    let mut edges = parse_input(input);

    while edges.len() > 1 {
        let min_edges = edges.iter().map(|(_, e)| e.len()).min().unwrap();
        let mut keys = vec![];
        for (l, r) in &edges {
            if r.len() == min_edges {
                keys.push(*l);
            }
        }

        for k in &keys {
            edges.remove(k);
        }

        for (_, r) in edges.iter_mut() {
            r.retain(|e| !keys.contains(e));
        }
    }

    edges.first_entry().unwrap().key().to_string()
}

// It's not beautiful but it works and i did not lookup any fancy graph algorithms...
fn part2(input: &str, fixed: [(i32, i32); 3], ret: usize) -> String {
    let edges_init = parse_input(input);

    let mut edges = edges_init.clone();

    let mut layers = vec![];
    while edges.len() > 1 {
        let min_edges = edges.iter().map(|(_, e)| e.len()).min().unwrap();
        let mut keys = vec![];
        for (l, r) in &edges {
            if r.len() == min_edges {
                keys.push(*l);
            }
        }

        for k in &keys {
            edges.remove(k);
        }

        for (_, r) in edges.iter_mut() {
            r.retain(|e| !keys.contains(e));
        }

        layers.push(keys);
    }

    let mut grid = BTreeMap::<usize, (i32, i32)>::new();
    let mut space_used = BTreeSet::<(i32, i32)>::new();

    grid.insert(*edges.first_key_value().unwrap().0, (0,0));

    let second_layer = layers.iter().rev().next().unwrap();

    grid.insert(second_layer[0], (1,0));
    let first_neighbors = &edges_init[&second_layer[0]];
    let mut direct = vec![];

    for e in second_layer.iter().skip(1) {
        if edges_init[e].intersection(first_neighbors).count() == 1 {
            grid.insert(*e, (-1, 0));
        } else {
            direct.push(*e)
        }
    }

    grid.insert(direct[0], (0, 1));
    grid.insert(direct[1], (0, -1));


    space_used.insert((0, 0));
    space_used.insert((1, 0));
    space_used.insert((-1, 0));
    space_used.insert((0, 1));
    space_used.insert((0, -1));


    for l in layers.iter().rev().skip(1) {
        for e in l {
            let neighbors = &edges_init[e];
            let mut options = BTreeSet::new();
            for n in neighbors {
                if let Some(&(x, y)) = grid.get(n) {
                    let mut local_options = BTreeSet::new();
                    local_options.insert((x+1,y));
                    local_options.insert((x-1, y));
                    local_options.insert((x, y+1));
                    local_options.insert((x, y-1));
                    local_options.retain(|e| !space_used.contains(e));

                    if options.is_empty() {
                        options = local_options;
                    } else {
                        options = options.intersection(&local_options).copied().collect();
                    }
                }
            }
            assert!(options.len() == 1);
            let coords = *options.first().unwrap();
            grid.insert(*e, coords);
            space_used.insert(coords);
        }
    }

    let p1_coords = grid[&1];

    fn rotate_90(p: (i32, i32)) -> (i32, i32) {
        (p.1, -p.0)
    }

    let p2_coords = grid[&2];
    let p3_coords = grid[&3];
    let ret_coords = grid[&ret];

    // Try with flipped x and non-flipped x to rotate
    for r in 0..4 {
        let mut p1_rot = p1_coords;
        let mut p2_rot = p2_coords;
        let mut p3_rot = p3_coords;
        let mut ret_rot = ret_coords;
        for _ in 0..r {
            p1_rot = rotate_90(p1_rot);
            p2_rot = rotate_90(p2_rot);
            p3_rot = rotate_90(p3_rot);
            ret_rot = rotate_90(ret_rot);
        }
        let translation = (fixed[0].0 - p1_rot.0, fixed[0].1 - p1_rot.1);
        if p2_rot.0 + translation.0 == fixed[1].0 && p2_rot.1 + translation.1 == fixed[1].1 
            && p3_rot.0 + translation.0 == fixed[2].0 && p3_rot.1 + translation.1 == fixed[2].1 {
            return format!("{},{}", ret_rot.0 + translation.0, ret_rot.1 + translation.1);
        }
    }

    // Flip everything on y axis

    let p1_coords = (-p1_coords.0, p1_coords.1);
    let p2_coords = (-p2_coords.0, p2_coords.1);
    let p3_coords = (-p3_coords.0, p3_coords.1);
    let ret_coords = (-ret_coords.0, ret_coords.1);


    for r in 0..4 {
        let mut p1_rot = p1_coords;
        let mut p2_rot = p2_coords;
        let mut p3_rot = p3_coords;
        let mut ret_rot = ret_coords;
        for _ in 0..r {
            p1_rot = rotate_90(p1_rot);
            p2_rot = rotate_90(p2_rot);
            p3_rot = rotate_90(p3_rot);
            ret_rot = rotate_90(ret_rot);
        }
        let translation = (fixed[0].0 - p1_rot.0, fixed[0].1 - p1_rot.1);
        if p2_rot.0 + translation.0 == fixed[1].0 && p2_rot.1 + translation.1 == fixed[1].1 
            && p3_rot.0 + translation.0 == fixed[2].0 && p3_rot.1 + translation.1 == fixed[2].1 {
            return format!("{},{}", ret_rot.0 + translation.0, ret_rot.1 + translation.1);
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day06_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "6");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO, [(11,20), (10,22), (12,20)], 7), "12,22");
    }
}
