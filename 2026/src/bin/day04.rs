use itertools::Itertools;

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];




fn solve_code(code: &str) -> usize {
    'lens:
    for i in 1..=code.len() {
        let instructions = code[0..i].chars().collect_vec();
        // check plausibility with incomplete instructions
        if check_instructions(&instructions, code) && find_colors(instructions, code) {
            return i;
        }
    }
    unreachable!();
}

fn find_colors(mut instructions: Vec<char>, code: &str) -> bool {
    'outer:
    for c_i in 0..instructions.len() {
        if instructions[c_i] == '?' {
            for col in COLORS {
                instructions[c_i] = col;
                if check_instructions(&instructions, code) {
                    continue 'outer;
                }
            }
            return false;
        }
    }
    return true;
}


fn check_instructions(instructions: &[char], code: &str) -> bool {
    let mut product = Vec::with_capacity(code.len());
    while product.len() + instructions.len() <= code.len() {
        product.extend_from_slice(instructions);
    }
    product.extend_from_slice(&instructions[0..(code.len() % instructions.len())]);
    
    for (&product_c, code_c) in product.iter().zip(code.chars()) {
        if code_c != '?' && product_c != '?' && product_c != code_c {
            return false;
        }
    }
    true
}


fn part1(input: &str) -> String {
    let mut result = 0;
    for code in input.split("\n").filter(|l| !l.is_empty()) {
        result += solve_code(code);
    }
    return result.to_string();
}

fn part2(input: &str) -> String {
    let code: String = input.chars().filter(|c| *c != '\n').collect();
    solve_code(&code).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day04_demo.txt");
    const DEMO2: &str = include_str!("../../input/day04_demo2.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "16");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO2), "16");
    }
}
