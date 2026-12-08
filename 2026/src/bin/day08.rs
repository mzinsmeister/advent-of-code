use itertools::Itertools;

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

fn naive(seed: &str, start: u64, length: u64) -> String {
    let mut pw = seed.chars().collect_vec();

    pw.reserve(length as usize);

    let mut n = 1usize;

    while pw.len() < (start + length) as usize {
        let chars = pw[n-1..(2*n-1)].to_vec();
        pw.extend(chars.iter().rev());
        n += 1;
    } 

    pw[start as usize..(start+length) as usize].iter().collect()
}

fn part1(input: &str) -> String {
    let mut lines = input.split("\n").filter(|l| !l.is_empty());
    let seed = lines.next().unwrap()[6..].to_owned();
    let start: u64 = lines.next().unwrap()[16..].parse::<u64>().unwrap() - 1;
    let length: u64 = lines.next().unwrap()[17..].parse().unwrap();
    let native_res = naive(&seed, start, length);
    for i in 0..length {
        let char = find_char(&seed, i + start);
        assert_eq!(char, native_res.chars().nth(i as usize).unwrap());
    }
    native_res
}

fn find_char(seed: &str, char: u64) -> char {
    if char < seed.len() as u64 {
        return seed.chars().nth(char as usize).unwrap();
    }
    let tail = char + 1 - seed.len() as u64;
    // Inverse sum formula
    let n_f = (-1.0 + (1.0 + (8.0 * (tail-1) as f64)).sqrt()) / 2.0;
    let lower_n = n_f.floor() as u64;
    let n_start = (lower_n * (lower_n + 1)) / 2;
    let pos_in_run = tail - n_start - 1;

    // Start pos of the run that produced us + position within the source run (reverse)
    let source = lower_n + (lower_n - pos_in_run);

    find_char(seed, source)
}

fn part2(input: &str) -> String {
    let mut lines = input.split("\n").filter(|l| !l.is_empty());
    let seed = lines.next().unwrap()[6..].to_owned();
    let start: u64 = lines.next().unwrap()[16..].parse::<u64>().unwrap() - 1 + 100000000000000;
    let length: u64 = lines.next().unwrap()[17..].parse().unwrap();

    let mut result = vec![];

    for i in 0..length {
        result.push(find_char(&seed, start + i));
    }

    result.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day08_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "dceacbed");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO), "edebcaac");
    }
}
