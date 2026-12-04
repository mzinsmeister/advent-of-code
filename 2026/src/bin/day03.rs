fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

fn part1(input: &str) -> String {
    let mut result = 0;
    let field: Vec<Vec<char>> = input.split("\n").filter(|l| !l.is_empty()).map(|l| l.chars().collect()).collect();
    for x1 in 0..field[0].len() {
        for y1 in 0..field.len() {
            if field[y1][x1] == '#' {
                for x2 in x1+1..field[0].len() {
                    if field[y1][x2] == '#' {
                        let y2 = y1 + (x2-x1);
                        if y2 < field.len() && field[y2][x1] == '#' && field[y2][x2] == '#' {
                            result += 1;
                        }
                    }
                }
            }
        }
    }
    result.to_string()
}

fn part2(input: &str) -> String {
        let mut result = 0;
    let field: Vec<Vec<char>> = input.split("\n").filter(|l| !l.is_empty()).map(|l| l.chars().collect()).collect();
    for x1 in 0..field[0].len() {
        for y1 in 0..field.len() {
            if field[y1][x1] == '#' {
                for x2 in x1+1..field[0].len() {
                    for y2 in y1..field.len() {
                        if field[y2][x2] == '#' {
                            let dx = x2-x1;
                            let dy = y2-y1;
                            let dx1 = -(dy as isize);
                            let dy1 = dx;

                            let x3 = (x1 as isize) + dx1;
                            let y3 = y1 + dy1;
                            let x4 = (x2 as isize) + dx1;
                            let y4 = y2 + dy1;

                            if x3 >= 0 && x4 >= 0 && y4 < field.len() {
                                let x3 = x3 as usize;
                                let x4 = x4 as usize;
                                if field[y3][x3] == '#' && field[y4][x4] == '#' {
                                    result += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day03_demo.txt");

    fn get_demos() -> Vec<&'static str> {
        DEMO.split("\n\n").filter(|l| !l.is_empty()).collect()
    }

    #[test]
    fn demo_part1() {
        let demos = get_demos();
        for i in 0..4 {
            assert_eq!(part1(demos[i]), "1");
        }
        for i in 4..8 {
            assert_eq!(part1(demos[i]), "2");
        }
        assert_eq!(part1(demos[8]), "5");
        assert_eq!(part1(demos[9]), "30");
    }

    #[test]
    fn demo_part2() {
        let demos = get_demos();
        for i in 10..14 {
            assert_eq!(part2(demos[i]), "1");
        }
        for i in 14..16 {
            assert_eq!(part2(demos[i]), "6");
        }
        assert_eq!(part2(demos[16]), "5");
        assert_eq!(part2(demos[17]), "196");
    }
}
