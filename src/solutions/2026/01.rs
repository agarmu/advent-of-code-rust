advent_of_code::solution!(2026, 1);

use std::num::ParseIntError;

use itertools::Itertools;

fn parse(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input
        .lines()
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
}

fn counts(input: &[u64]) -> [usize; 1000] {
    let mut counts = [0; 1000];
    for &id in input {
        counts[id as usize] += 1;
    }
    counts
}

pub fn part_one(input: &[u64]) -> Option<u64> {
    counts(input)
        .into_iter()
        .enumerate()
        .filter(|&(_, n)| n > 0)
        .k_largest_by_key(3, |&(_, n)| n)
        .map(|(id, _)| id as u64)
        .reduce(u64::wrapping_mul)
}

pub fn part_two(input: &[u64]) -> Option<u64> {
    counts(input)
        .into_iter()
        .enumerate()
        .filter(|&(_, n)| n > 0)
        .k_smallest_by_key(3, |&(_, n)| n)
        .map(|(id, _)| id as u64)
        .reduce(u64::wrapping_mul)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(193050));
    }
}
