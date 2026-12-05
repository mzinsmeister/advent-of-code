use core::num;
use std::{collections::{BTreeSet, HashSet}, hash::Hash};

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

enum Button {
    Num(u32),
    Mul(u32),
    Div(u32),
    Rep(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &str) -> Self {
        if input.contains("->") {
            let (left, right) = input.split_once("->").unwrap();
            return Self::Rep(left.parse().unwrap(), right.parse().unwrap())
        }
        let first_char = input.chars().next().unwrap();
        if first_char.is_numeric() {
            Self::Num(input.parse().unwrap())
        } else if first_char == '*' {
            Self::Mul(input[1..].parse().unwrap())
        } else if first_char == '/' {
            Self::Div(input[1..].parse().unwrap())
        } else if input == "oct" {
            Self::Oct
        } else {
            assert_eq!(input, "bksp");
            Self::Bksp
        }
    }

    fn apply(self: &Button, n: u32) -> u32 {
        match self {
            Button::Num(m) => n * 10 + m,
            Button::Mul(m) => n * m,
            Button::Div(m) => n / m,
            Button::Rep(m, r) => {
                let mut str = n.to_string();
                str = str.replace(&m.to_string(), &r.to_string());
                str.parse().unwrap()
            },
            Button::Oct => {
                let octstr = format!("{:o}", n);
                octstr.parse().unwrap()
            },
            Button::Bksp => n / 10,
        }
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    let input_preprocessed = input.trim().strip_prefix("[").unwrap().strip_suffix("]").unwrap();
    input_preprocessed.split("] [").map(|b| Button::parse(b)).collect()
}

fn part1(input: &str) -> String {
    let buttons = parse_input(input);
    let mut numbers: Vec<BTreeSet<u32>> = Vec::with_capacity(4);

    numbers.push(BTreeSet::new());

    numbers[0].insert(0);

    for i in 1..=3 {
        let mut curset = BTreeSet::new();
        for n in numbers[i-1].iter() {
            for b in buttons.iter() {
                curset.insert(b.apply(*n));
            }
        }
        numbers.push(curset);
    }
    
    let mut total = BTreeSet::new();
    for n in numbers {
        total.extend(n);
    }
    total.iter().sum::<u32>().to_string()
}

fn part2(input: &str) -> String {
    let buttons = parse_input(input);
    let mut numbers: BTreeSet<u32> = BTreeSet::new();

    numbers.insert(0);

    loop {
        let mut changes = BTreeSet::new();

        for n in numbers.iter() {
            for b in buttons.iter() {
                let new = b.apply(*n);
                if new <= 9999 && !numbers.contains(&new) {
                    changes.insert(new);
                }
            }
        }

        numbers.extend(changes.iter());

        if changes.len() == 0 {
            break;
        }
    }
    
    numbers.iter().sum::<u32>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day05_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "4268");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO), "35332647");
    }
}
