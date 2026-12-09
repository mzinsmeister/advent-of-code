use std::iter;

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

type Grid = Vec<Vec<char>>;
type Pos = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    /// Only called on interior cells, so the border keeps this in bounds.
    fn step(self, (x, y): Pos) -> Pos {
        match self {
            Direction::Up => (x, y - 1),
            Direction::Down => (x, y + 1),
            Direction::Left => (x - 1, y),
            Direction::Right => (x + 1, y),
        }
    }
}

const TILES: [char; 6] = ['|', '-', 'L', 'F', '7', 'J'];

/// Whether `c` is open towards `dir`; `None` for an empty cell.
fn check_connection(c: char, dir: Direction) -> Option<bool> {
    match (c, dir) {
        ('F', Direction::Up) | ('F', Direction::Left) => Some(false),
        ('L', Direction::Down) | ('L', Direction::Left) => Some(false),
        ('-', Direction::Up) | ('-', Direction::Down) => Some(false),
        ('|', Direction::Left) | ('|', Direction::Right) => Some(false),
        ('7', Direction::Up) | ('7', Direction::Right) => Some(false),
        ('J', Direction::Down) | ('J', Direction::Right) => Some(false),
        ('#', _) => Some(false),
        ('.', _) => None,
        _ => Some(true),
    }
}

/// Whether the neighbour of `pos` in direction `dir` is open towards `pos`.
fn connection(grid: &Grid, pos: Pos, dir: Direction) -> Option<bool> {
    let (x, y) = dir.step(pos);
    check_connection(grid[y][x], dir.opposite())
}

fn opens(tile: char, dir: Direction) -> bool {
    check_connection(tile, dir) == Some(true)
}

/// No known neighbour disagrees with `tile` at `pos`.
fn fits(grid: &Grid, tile: char, pos: Pos) -> bool {
    Direction::ALL
        .into_iter()
        .all(|d| connection(grid, pos, d) != Some(!opens(tile, d)))
}

/// The tile an empty cell is forced to be by its neighbours, if any.
fn forced_tile(grid: &Grid, pos: Pos) -> Option<char> {
    let con = |d| connection(grid, pos, d);
    TILES.into_iter().find(|&t| {
        let all = |open, want: fn(Option<bool>) -> bool| {
            Direction::ALL.into_iter().filter(|&d| opens(t, d) == open).all(|d| want(con(d)))
        };
        all(true, |c| c == Some(true))
            || (all(false, |c| c == Some(false)) && all(true, |c| c != Some(false)))
    })
}

fn neighbours(pos: Pos) -> [Pos; 4] {
    Direction::ALL.map(|d| d.step(pos))
}

fn propagate(grid: &mut Grid, mut todo: Vec<Pos>) {
    while let Some((x, y)) = todo.pop() {
        if grid[y][x] != '.' {
            continue;
        }
        if let Some(tile) = forced_tile(grid, (x, y)) {
            grid[y][x] = tile;
            todo.extend(neighbours((x, y)));
        }
    }
}

fn interior(grid: &Grid) -> impl Iterator<Item = Pos> {
    let (w, h) = (grid[0].len(), grid.len());
    (1..h - 1).flat_map(move |y| (1..w - 1).map(move |x| (x, y)))
}

/// Parses the grid, walls it in with a border nothing connects to, and fills in forced tiles.
fn deduce(input: &str) -> Grid {
    let mut grid: Grid = input.lines().filter(|l| !l.is_empty()).map(|l| l.chars().collect()).collect();
    grid.insert(0, iter::repeat_n('-', grid[0].len()).collect());
    grid.push(iter::repeat_n('-', grid[0].len()).collect());
    for row in grid.iter_mut() {
        row.insert(0, '|');
        row.push('|');
    }

    let all = interior(&grid).collect();
    propagate(&mut grid, all);
    grid
}

fn get_time(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn calc_score(grid: &Grid) -> String {
    interior(grid)
        .map(|(x, y)| get_time(grid[y][x]) * (y + (x - 1) * 1000))
        .sum::<usize>()
        .to_string()
}

fn part1(input: &str) -> String {
    calc_score(&deduce(input))
}

enum Walk {
    /// Reached an empty cell.
    Open,
    /// Came back to the start after this many cells.
    Closed(usize),
    Blocked,
}

/// Follows the pipes from the tile at `start` until they stop or loop back.
fn walk(grid: &Grid, start: Pos) -> Walk {
    let (mut pos, mut from) = (start, None);
    for len in 1.. {
        let tile = grid[pos.1][pos.0];
        let out = Direction::ALL.into_iter().find(|&d| opens(tile, d) && Some(d) != from).unwrap();
        let next = out.step(pos);
        match check_connection(grid[next.1][next.0], out.opposite()) {
            None => return Walk::Open,
            Some(false) => return Walk::Blocked,
            Some(true) if next == start => return Walk::Closed(len),
            Some(true) => (pos, from) = (next, Some(out.opposite())),
        }
    }
    unreachable!()
}

/// Whether `tile` at `pos` could be right: after deducing what it forces, the path through it
/// must neither dead-end nor close into a loop that misses some of the `target` cells.
fn possible(grid: &Grid, pos: Pos, tile: char, target: usize) -> bool {
    let mut grid = grid.clone();
    grid[pos.1][pos.0] = tile;
    propagate(&mut grid, neighbours(pos).to_vec());
    match walk(&grid, pos) {
        Walk::Open => true,
        Walk::Closed(len) => len == target,
        Walk::Blocked => false,
    }
}

/// Repeatedly gives every empty cell the only tile that could be right there.
fn part2(input: &str) -> String {
    let mut grid = deduce(input);
    let target = interior(&grid).filter(|&(x, y)| grid[y][x] != '#').count();

    let mut changed = true;
    while changed {
        changed = false;
        for pos in interior(&grid).collect::<Vec<_>>() {
            if grid[pos.1][pos.0] != '.' {
                continue;
            }
            let options: Vec<char> = TILES
                .into_iter()
                .filter(|&t| fits(&grid, t, pos) && possible(&grid, pos, t, target))
                .collect();
            if let [tile] = options[..] {
                grid[pos.1][pos.0] = tile;
                propagate(&mut grid, neighbours(pos).to_vec());
                changed = true;
            }
        }
    }
    assert!(!grid.iter().flatten().any(|&c| c == '.'), "stuck with empty cells left");

    calc_score(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day09_demo.txt");
    const DEMO2: &str = include_str!("../../input/day09_demo2.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "1853455");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO2), "2663193");
    }
}
