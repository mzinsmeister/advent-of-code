use itertools::Itertools;


fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn dist(c1: char, c2: char) -> usize {
    let pos1 = ORDER.iter().position(|&c| c==c1).unwrap() as i32;
    let pos2 = ORDER.iter().position(|&c| c==c2).unwrap() as i32;
    let d = (pos2-pos1).rem_euclid(6) as usize;
    if d == 0 {
        6
    } else {
        d
    }
}

fn part1(input: &str) -> String {
    let mut dist_sum = 0;
    let chars: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    let mut cur = 'r';
    for char in chars.iter() {
        dist_sum += dist(cur, *char);
        cur = *char;
    }
    dist_sum.to_string()
}

fn part2(input: &str) -> String {
    let counts = input.chars().counts();
    let mut dist_sum = 6 * counts.get(&'r').cloned().unwrap_or_default();
    let mut last = 'r';
    for i in (1..6).rev() {
        let count = counts.get(&ORDER[i]).cloned().unwrap_or_default();
        if count != 0 {
            dist_sum += dist(last, ORDER[i]);
            dist_sum += 6 * (count - 1);
            last = ORDER[i];
        }
    }
    dist_sum.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_part1() {
        assert_eq!(part1("roygbv"), "11");
        assert_eq!(part1("vbgyor"), "30");
        assert_eq!(part1("vvvvvv"), "35");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
