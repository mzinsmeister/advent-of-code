use std::fmt::Display;
use std::io;

pub fn run<A: Display, B: Display>(part1: fn(&str) -> A, part2: fn(&str) -> B) -> io::Result<()> {
    let input = io::read_to_string(io::stdin().lock())?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}
