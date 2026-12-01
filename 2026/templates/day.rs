fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

fn part1(_input: &str) -> String {
    "unsolved".to_owned()
}

fn part2(_input: &str) -> String {
    "unsolved".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/dayNN_demo.txt");

    #[test]
    #[ignore = "fill in the expected demo answer"]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "TODO");
    }

    #[test]
    #[ignore = "fill in the expected demo answer"]
    fn demo_part2() {
        assert_eq!(part2(DEMO), "TODO");
    }
}
