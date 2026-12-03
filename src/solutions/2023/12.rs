use itertools::Itertools;

advent_of_code::solution!(2023, 12);

use advent_of_code::util::ParseExt;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Spring {
    Working,
    Damaged,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Record {
    springs: Vec<Spring>,
    counts: Vec<usize>,
}

impl Record {
    fn parse(x: &str) -> Self {
        let (f, l) = x.split_once(" ").unwrap();
        let springs = f.bytes().map(Spring::parse).collect_vec();
        let counts = l.iter_unsigned().map(|x| x as usize).collect_vec();
        Self { springs, counts }
    }

    fn unfold(&self) -> Self {
        let springs = vec![self.springs.as_slice(); 5].join(&Spring::Unknown);
        let counts = self.counts.repeat(5);
        Self { springs, counts }
    }

    fn count_valid_arrangements(mut self) -> u64 {
        // we add an extra value at the end to make recursion simpler
        // (since we don't care about working springs at all-- just use that)
        self.springs.push(Spring::Working);
        let mut memo = vec![vec![None; self.springs.len()]; self.counts.len()];
        Record::memoized_counting(&self.springs, &self.counts, &mut memo)
    }
    fn memoized_counting(
        springs: &[Spring],
        counts: &[usize],
        memo: &mut [Vec<Option<u64>>],
    ) -> u64 {
        if counts.is_empty() {
            if springs.contains(&Spring::Damaged) {
                0
            } else {
                1
            }
        } else if springs.len() < counts.iter().sum::<usize>() + counts.len() {
            return 0;
        } else if let Some(c) = memo[counts.len() - 1][springs.len() - 1] {
            c
        } else {
            let mut arrangements = 0;
            if springs[0] != Spring::Damaged {
                arrangements += Record::memoized_counting(&springs[1..], counts, memo);
            }
            let next_grp = counts[0];
            if !springs[..next_grp].contains(&Spring::Working)
                && springs[next_grp] != Spring::Damaged
            {
                arrangements +=
                    Record::memoized_counting(&springs[(next_grp + 1)..], &counts[1..], memo);
            }
            memo[counts.len() - 1][springs.len() - 1] = Some(arrangements);
            arrangements
        }
    }
}

impl Spring {
    fn parse(x: u8) -> Self {
        match x {
            b'.' => Self::Working,
            b'?' => Self::Unknown,
            b'#' => Self::Damaged,
            _ => unreachable!(),
        }
    }
}

fn parse(input: &str) -> Option<Vec<Record>> {
    Some(input.lines().map(Record::parse).collect())
}

pub fn part_one(input: &[Record]) -> Option<u64> {
    Some(
        input
            .iter()
            .cloned()
            .map(|x| Record::count_valid_arrangements(x))
            .sum(),
    )
}

pub fn part_two(input: &[Record]) -> Option<u64> {
    Some(
        input
            .iter()
            .map(|x| Record::count_valid_arrangements(x.unfold()))
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(525152));
    }
}
