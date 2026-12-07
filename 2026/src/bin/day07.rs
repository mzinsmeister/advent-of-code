use std::collections::HashMap;

use z3::{SatResult, ast::{Ast, Real}};

fn main() -> std::io::Result<()> {
    aoc_2026::run(part1, part2)
}

enum Inst {
    Abs((i32, i32)),
    Rel((i32, i32), String),
    Between(String, String)
}

fn parse_inst(input: &str) -> (String, Inst) {
    let abs_regex = regex::regex!("([A-Z]*) is at ([0-9]*),([0-9]*)");
    let rel_regex = regex::regex!("([A-Z]*) is ([+-][0-9]*),([+-][0-9]*) from ([A-Z]*)");
    let bet_regex = regex::regex!("([A-Z]*) is between ([A-Z]*) and ([A-Z]*)");

    if let Some(captures) = abs_regex.captures(input) {
        (captures[1].to_owned(), Inst::Abs((captures[2].parse().unwrap(), captures[3].parse().unwrap())))
    } else if let Some(captures) = rel_regex.captures(input) {
        (captures[1].to_owned(), Inst::Rel((captures[2].parse().unwrap(), captures[3].parse().unwrap()), captures[4].to_owned()))
    } else {
        let captures = bet_regex.captures(input).unwrap();
        (captures[1].to_owned(), Inst::Between(captures[2].to_owned(), captures[3].to_owned()))
    }

}

fn part1(input: &str) -> String {
    let mut insts: HashMap<String, Inst> = input.split("\n").filter(|l| !l.is_empty()).map(|l| parse_inst(l)).collect();

    let mut positions: HashMap<String, (i32, i32)> = insts.iter().filter_map(|(s, i)| match i {
        Inst::Abs(p) => Some((s.to_owned(), *p)),
        _ => None
    }).collect();

    insts.retain(|_, i| !matches!(i, Inst::Abs(_)));

    let mut last_positions_len = 0;

    while last_positions_len != positions.len() {
        last_positions_len = positions.len();
        let mut found_keys = vec![];
        for (s, i) in &insts {
            match i {
                Inst::Rel(p, r) => {
                    if let Some(p_r) = positions.get(r) {
                        positions.insert(s.to_owned(), (p_r.0 + p.0, p_r.1 + p.1));
                        found_keys.push(s.clone());
                    }
                },
                Inst::Between(a, b) => {
                    if let Some(p_a) = positions.get(a) && let Some(p_b) = positions.get(b) {
                        positions.insert(s.to_owned(), (((p_a.0 + p_b.0) / 2), ((p_a.1 + p_b.1) / 2)));
                        found_keys.push(s.clone());
                    }
                },
                _ => unreachable!()
            }
        }
        for f in found_keys {
            insts.remove(&f);
        }
    }

    let result = positions["SHOVEL"];
    format!("{},{}", result.0, result.1)
}

fn part2(input: &str) -> String {
    let insts: Vec<(String, Inst)> = input.split("\n").filter(|l| !l.is_empty()).map(|l| parse_inst(l)).collect();

    // Create a Z3 solver
    let solver = z3::Solver::new();

    for (s, inst) in insts {
        // Declare symbolic integer variables
        let x = Real::new_const(format!("{}_x", s));
        let y = Real::new_const(format!("{}_y", s));

        match inst {
            Inst::Abs(p) => {
                solver.assert(x.eq(Real::from_rational(p.0 as i64, 1)));
                solver.assert(y.eq(Real::from_rational(p.1 as i64, 1)));
            },
            Inst::Rel(p, r) => {
                let rx = Real::new_const(format!("{}_x", r));
                let ry = Real::new_const(format!("{}_y", r));
                solver.assert(x.eq(rx + Real::from_rational(p.0 as i64, 1)));
                solver.assert(y.eq(ry + Real::from_rational(p.1 as i64, 1)));
            },
            Inst::Between(a, b) => {
                let ax = Real::new_const(format!("{}_x", a));
                let ay = Real::new_const(format!("{}_y", a));
                let bx = Real::new_const(format!("{}_x", b));
                let by = Real::new_const(format!("{}_y", b));
                solver.assert(x.eq((ax + bx) / Real::from_rational(2, 1)));
                solver.assert(y.eq((ay + by) / Real::from_rational(2, 1)));
            },
        }
    }
    

    // Solve the system of equations
    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();

            let xvar = Real::new_const("X_x");
            let yvar = Real::new_const("X_y");

            let x_val = model.eval(&xvar, true).unwrap();
            let y_val = model.eval(&yvar, true).unwrap();

            format!("{},{}", x_val.to_int().simplify().as_i64().unwrap(), y_val.to_int().simplify().as_i64().unwrap())
        }

        SatResult::Unsat => {
            unreachable!("No solution exists.");
        }

        SatResult::Unknown => {
            unreachable!("Z3 could not determine a solution.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../input/day07_demo.txt");

    #[test]
    fn demo_part1() {
        assert_eq!(part1(DEMO), "10185,13797");
    }
}
