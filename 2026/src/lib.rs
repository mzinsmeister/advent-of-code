use std::fmt::Display;
use std::io;
use std::time::Instant;

pub fn run<A: Display, B: Display>(part1: fn(&str) -> A, part2: fn(&str) -> B) -> io::Result<()> {
    let input = io::read_to_string(io::stdin().lock())?;
    let timed = std::env::var_os("AOC_TIME").is_some();
    run_part(1, part1, &input, timed);
    run_part(2, part2, &input, timed);
    Ok(())
}

fn run_part<T: Display>(part: u8, solve: fn(&str) -> T, input: &str, timed: bool) {
    let started_at = timed.then(Instant::now);
    let answer = solve(input);
    let elapsed = started_at.map(|start| start.elapsed());
    println!("Part {part}: {answer}");
    if let Some(elapsed) = elapsed {
        eprintln!("Part {part} elapsed: {elapsed:.3?}");
    }
}
