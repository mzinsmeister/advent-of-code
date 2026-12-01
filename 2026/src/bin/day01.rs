use itertools::Itertools;

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

fn part1(input: &str) -> String {
    input.split("\n")
        .filter(|l| !l.is_empty())
        .sorted()
        .chunk_by(|l| *l)
        .into_iter()
        .map(|(s1, a)| (s1, a.count()))
        //.inspect(|e| println!("{:?}", e))
        .sorted_by(|(_, a), (_, b)| b.cmp(&a))
        .take(3)
        .map(|(l, _)| l.parse::<u32>().unwrap())
        .product::<u32>()
        .to_string()
}

fn part2(input: &str) -> String {
    input.split("\n")
        .filter(|l| !l.is_empty())
        .sorted()
        .chunk_by(|l| *l)
        .into_iter()
        .map(|(s1, a)| (s1, a.count()))
        //.inspect(|e| println!("{:?}", e))
        .sorted_by(|(_, a), (_, b)| a.cmp(&b))
        .take(3)
        .map(|(l, _)| l.parse::<u32>().unwrap())
        .product::<u32>()
        .to_string()}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day01_demo.txt");

    #[test]
    #[ignore = "fill in the expected demo answer"]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "186276");
    }

    #[test]
    #[ignore = "fill in the expected demo answer"]
    fn demo_part2() {
        assert_eq!(part2(DEMO), "193050");
    }
}
