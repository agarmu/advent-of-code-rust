advent_of_code::solution!(2024, 3);

use advent_of_code::util::ParseExt;

use regex::Regex;

struct Mul {
    lhs: i64,
    rhs: i64,
}
impl Mul {
    const fn compute(&self) -> i64 {
        self.lhs * self.rhs
    }
}

enum Instr {
    Do,
    Dont,
    Multiply(Mul),
}

impl Instr {
    fn compute(&self, enable: &mut bool) -> i64 {
        use Instr::{Do, Dont, Multiply};
        match self {
            Do => {
                *enable = true;
                0
            }
            Dont => {
                *enable = false;
                0
            }
            Multiply(x) => {
                if *enable {
                    x.compute()
                } else {
                    0
                }
            }
        }
    }
}

fn part_one(input: &[Instr]) -> Option<i64> {
    Some(
        input
            .iter()
            .filter_map(|x| match x {
                Instr::Multiply(m) => Some(m.compute()),
                _ => None,
            })
            .sum(),
    )
}

fn parse(input: &str) -> Option<Vec<Instr>> {
    let regex = Regex::new(r"(mul\((\d+),(\d+)\)|do?\(\)|don't\(\))").unwrap();
    Some(
        regex
        .captures_iter(input)
        .map(|c| {
            let mut q = c.iter();
            let fst = q.next().unwrap().unwrap();
            let r = fst.as_str();
            if r.as_bytes()[0] == b'm' {
                // in the mul case
                let _ = q.next();
                let arg1 = q.next().unwrap().unwrap().as_str();
                let arg2 = q.next().unwrap().unwrap().as_str();
                let lhs = arg1.signed();
                let rhs = arg2.signed();
                Instr::Multiply(Mul { lhs, rhs })
            } else if r.as_bytes()[2] == b'(' {
                return Instr::Do;
            } else {
                return Instr::Dont;
            }
        })
        .collect::<Vec<_>>(),
    )
}

fn part_two(input: &[Instr]) -> Option<i64> {
    let mut sum = 0;
    let mut enable = true;
    for x in input {
        sum += x.compute(&mut enable);
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(161));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(48));
    }
}
