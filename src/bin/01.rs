advent_of_code::solution!(1);

use std::num::ParseIntError;

use itertools::Itertools;

fn parse(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input
        .lines()
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
}

pub fn part_one(input: &[u64]) -> Option<u64> {
    input
        .iter()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|x| *x.0)
        .reduce(u64::wrapping_mul)
}

pub fn part_two(input: &[u64]) -> Option<u64> {
    input
        .iter()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|x| *x.0)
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
