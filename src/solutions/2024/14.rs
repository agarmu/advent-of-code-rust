use std::cmp::max;

use advent_of_code::util::Vec2;
use itertools::Itertools;
use num::Integer;

advent_of_code::solution!(2024, 14);

const SIZE: Vec2<usize> = Vec2::new(101, 103);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Robot {
    position: Vec2<usize>,
    velocity: Vec2<usize>,
}

impl Robot {
    fn new((position, velocity): (Vec2<i64>, Vec2<i64>), size: Vec2<usize>) -> Self {
        Self {
            position: wrap(position, size),
            velocity: wrap(velocity, size),
        }
    }

    fn elapse(mut self, dt: usize, size: Vec2<usize>) -> Self {
        self.position = (self.position + self.velocity * dt) % size;
        self
    }

    const fn quadrant(self, size: Vec2<usize>) -> Option<usize> {
        if (size.y % 2 == 1 && self.position.y == size.y / 2)
            || (size.x % 2 == 1 && self.position.x == size.x / 2)
        {
            None
        } else {
            Some(
                match (
                    (self.position.x < size.x / 2),
                    (self.position.y < size.y / 2),
                ) {
                    (true, true) => 0,
                    (true, false) => 1,
                    (false, true) => 2,
                    (false, false) => 3,
                },
            )
        }
    }
}

fn wrap(v: Vec2<i64>, size: Vec2<usize>) -> Vec2<usize> {
    Vec2::new(
        v.x.rem_euclid(size.x as i64) as usize,
        v.y.rem_euclid(size.y as i64) as usize,
    )
}

fn parse_single(x: &str) -> Option<Vec2<i64>> {
    let (_, x) = x.split_once("=")?;
    let (l, r) = x.split_once(",")?;
    Some(Vec2::new(l.parse().ok()?, r.parse().ok()?))
}

type RawRobot = (Vec2<i64>, Vec2<i64>);

fn parse(input: &str) -> Option<Vec<RawRobot>> {
    input
        .trim()
        .lines()
        .map(|x| {
            let (p, v) = x.split_once(" ")?;
            Some((parse_single(p)?, parse_single(v)?))
        })
        .collect()
}

pub fn part_one_inner(input: &[RawRobot], size: Vec2<usize>) -> usize {
    input
        .iter()
        .map(|&x| Robot::new(x, size))
        .map(|x| x.elapse(100, size))
        .filter_map(|x| x.quadrant(size))
        .fold([0usize; 4], |mut lst, i| {
            lst[i] += 1;
            lst
        })
        .into_iter()
        .product()
}

pub fn part_one(input: &[RawRobot]) -> Option<usize> {
    Some(part_one_inner(input, SIZE))
}

pub fn part_two_inner(input: &[RawRobot], size: Vec2<usize>) -> Option<usize> {
    let mut robots = input.iter().map(|&x| Robot::new(x, size)).collect_vec();
    // cannot calculate using Chinese Remainder Theorem in this case
    let egcd = (size.x as i64).extended_gcd(&(size.y as i64));
    if egcd.gcd != 1 {
        None
    } else {
        let mut varx = usize::MAX;
        let mut vary = usize::MAX;

        let mut ix = 0;
        let mut iy = 0;

        for time in 0..max(size.x, size.y) {
            // integer division is close enough
            let xavg = robots.iter().map(|x| x.position.x).sum::<usize>() / robots.len();
            let yavg = robots.iter().map(|x| x.position.y).sum::<usize>() / robots.len();

            let xerr = robots
                .iter()
                .map(|r| r.position.x.abs_diff(xavg))
                .map(|x| x * x)
                .sum::<usize>();

            let yerr = robots
                .iter()
                .map(|r| r.position.y.abs_diff(yavg))
                .map(|y| y * y)
                .sum::<usize>();

            if time < size.x && xerr < varx {
                varx = xerr;
                ix = time;
            }
            if time < size.y && yerr < vary {
                vary = yerr;
                iy = time;
            }
            robots.iter_mut().for_each(|x| *x = x.elapse(1, size));
        }

        let prod = size.x * size.y;
        let a = (size.x as i64 * egcd.x).rem_euclid(prod as i64) as usize;
        let b = (size.y as i64 * egcd.y).rem_euclid(prod as i64) as usize;

        // Combine indices using the Chinese Remainder Theorem to get index mod 10403.
        let t = (a * iy + b * ix) % prod;

        // reset to print properly
        //print_grid(&robots, size, size.x * size.y + t - max(size.x, size.y));
        Some(t)
    }
}

pub fn part_two(input: &[RawRobot]) -> Option<usize> {
    part_two_inner(input, SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", YEAR, DAY);
        let result = part_one_inner(&parse(&input).unwrap(), Vec2::new(11, 7));
        assert_eq!(result, 12);
    }
}
