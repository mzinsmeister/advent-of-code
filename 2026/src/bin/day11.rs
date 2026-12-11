use std::{collections::{BTreeMap, BTreeSet, HashSet}, ops::Bound::{Included, Unbounded}};

use rand::{RngExt, SeedableRng};

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

#[derive(Debug, Clone, Copy)]
enum Inst {
    Plus(i64),
    Minus(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conditional {
    Gt,
    Lt,
}

fn parse_instructions(input: &str) -> Vec<(Inst, Option<(Conditional, i64)>)> {
    fn parse_cond(c: &str) -> (Conditional, i64) {
        if let Some(r) = c.strip_prefix("acc < ") {
            (Conditional::Lt, r.parse().unwrap())
        } else {
            let r = c.strip_prefix("acc > ").unwrap();
            (Conditional::Gt, r.parse().unwrap())
        }
    }

    fn parse_inst(i: &str) -> Inst {
        let rhs = i.strip_prefix("acc = ").unwrap();
        if let Some(r) = rhs.strip_prefix("acc + ") {
            Inst::Plus(r.parse().unwrap())
        } else {
            let (l, _) = rhs.split_once(" - ").unwrap();
            Inst::Minus(l.parse().unwrap())
        }
    }

    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| match l.split_once(" if ") {
            Some((i, c)) => (parse_inst(i), Some(parse_cond(c))),
            None => (parse_inst(l), None),
        })
        .collect()
}

fn eval(mut acc: i64, insts: &[(Inst, Option<(Conditional, i64)>)]) -> i64 {
    for (inst, cond) in insts.iter() {
        let holds = match cond {
            Some((Conditional::Gt, r)) => acc > *r,
            Some((Conditional::Lt, r)) => acc < *r,
            None => true,
        };
        if !holds {
            continue;
        }
        acc = match inst {
            Inst::Plus(r) => acc + *r,
            Inst::Minus(l) => l- acc,
        };
    }
    acc
}

fn part1(input: &str) -> String {
    let insts = parse_instructions(input);

    let mut acc = 2026;

    for (inst, cond) in insts.iter() {
        let holds = match cond {
            Some((Conditional::Gt, r)) => acc > *r,
            Some((Conditional::Lt, r)) => acc < *r,
            None => true,
        };
        if !holds {
            continue;
        }
        match inst {
            Inst::Plus(r) => acc += *r,
            Inst::Minus(l) => acc = *l - acc,
        }
    }

    acc.to_string()
}

fn count(number: i64, insts: &[(usize, (Inst, Option<(Conditional, i64)>))]) -> usize {
    if insts.len() == 0 {
        return 1;
    }
    let (i, (inst, cond)) = insts.last().unwrap();
    let before = match inst {
        Inst::Plus(r) => {
            number - *r
        },
        Inst::Minus(l) => {
            *l - number
        },
    };
    let before_holds = if let Some((cond, r)) = cond {
        match cond {
            Conditional::Gt => before > *r,
            Conditional::Lt => before < *r,
        }
    } else { true };
    let after_holds = if let Some((cond, r)) = cond {
        match cond {
            Conditional::Gt => number > *r,
            Conditional::Lt => number < *r,
        }
    } else { true };

    let mut result = 0;
    if before_holds {
        result += count(before, &insts[0..insts.len()-1]);
    }
    if !after_holds {
        result += count(number, &insts[0..insts.len()-1])
    }
    result
}



fn part2(input: &str) -> String {
    let insts = parse_instructions(input);

    let mut ranges = Vec::from([((i64::MIN, i64::MAX), 1u64)]);

    for (inst, cond) in &insts {
        let mut ranges_new = vec![];
        for &(range, count) in ranges.iter() {
            let apply_range = if let Some((cond, r)) = cond {
                if range.0 <= *r && range.1 >= *r {
                    match cond {
                        Conditional::Gt => {
                            ranges_new.push(((range.0, *r), count));
                            (r.saturating_add(1), range.1)
                        },
                        Conditional::Lt => {
                            ranges_new.push(((*r, range.1), count));
                            (range.0, r.saturating_sub(1))
                        },
                    }
                } else if range.1 < *r && *cond == Conditional::Gt || range.0 > *r && *cond == Conditional::Lt {
                    // This instruction will do nothing to this range
                    ranges_new.push((range, count));
                    continue;
                } else {
                    range
                }
            } else { range };
            match inst {
                Inst::Plus(r) => {
                    ranges_new.push(((apply_range.0.saturating_add(*r), apply_range.1.saturating_add(*r)), count))
                }
                Inst::Minus(l) => {
                    ranges_new.push(((l.saturating_sub(apply_range.1), l.saturating_sub(apply_range.0)), count))
                }
            }
        }
        // Difference sweep: +count at start, -count after end.
        let mut delta: BTreeMap<i64, i64> = BTreeMap::new();
        for &((s, e), c) in &ranges_new {
            if s > e {
                continue;
            }
            *delta.entry(s).or_default() += c as i64;
            if let Some(e1) = e.checked_add(1) {
                *delta.entry(e1).or_default() -= c as i64;
            }
        }
        let mut ranges_new_single: Vec<((i64, i64), u64)> = vec![];
        let mut acc = 0i64;
        let mut prev: Option<i64> = None;
        for (&x, &d) in &delta {
            if let Some(p) = prev && acc > 0 {
                ranges_new_single.push(((p, x - 1), acc as u64));
            }
            acc += d;
            prev = Some(x);
        }
        if let Some(p) = prev && acc > 0 {
            ranges_new_single.push(((p, i64::MAX), acc as u64));
        }
        ranges = ranges_new_single;
    }

    for (range, count) in ranges {
        if range.0 <= 2026 && range.1 >= 2026 {
            return count.to_string();
        }
    }

    0.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day11_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "3545");
    }

    #[test]
    fn demo_part2() {
        assert_eq!(part2(DEMO), "40");
    }
}
