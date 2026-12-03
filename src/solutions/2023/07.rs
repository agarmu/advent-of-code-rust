use std::{cmp::Ordering, collections::HashMap};

use itertools::Itertools;

advent_of_code::solution!(2023, 7);

use advent_of_code::util::ParseExt;

fn parse_char<const J: u8>(x: u8) -> u8 {
    match x {
        b'A' => 14,
        b'K' => 13,
        b'Q' => 12,
        b'J' => J,
        b'T' => 10,
        u => u - b'0',
    }
}
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum GameRank {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

#[derive(Clone)]
pub struct Game<const J: u8> {
    values: Vec<u8>,
    bid: usize,
    rank: GameRank,
}
pub fn get_rank(x: &[usize]) -> GameRank {
    use GameRank::*;
    match x.len() {
        1 => FiveOfAKind, // five of a kind
        2 => {
            if x[0] == 4 {
                FourOfAKind
            } else {
                FullHouse
            }
        }
        3 => {
            if x[0] == 3 {
                ThreeOfAKind
            } else {
                TwoPair
            }
        }
        4 => OnePair,
        5 => HighCard,
        _ => unreachable!(),
    }
}
fn parse(input: &str) -> Option<Vec<(&str, usize)>> {
    input
        .lines()
        .map(|x| {
            let (a, b) = x.trim().split_once(' ')?;
            Some((a, b.iter_unsigned().next()? as usize))
        })
        .collect()
}

impl<const J: u8> Game<J> {
    fn new(a: &str, bid: usize) -> Self {
        let values = a.bytes().map(parse_char::<J>).collect_vec();
        let mut countmap = HashMap::<u8, usize>::with_capacity(5);
        for x in &values {
            *countmap.entry(*x).or_insert(0) += 1;
        }
        let jokercount = countmap.remove(&1).unwrap_or(0);
        let rank = if jokercount == 5 {
            GameRank::FiveOfAKind
        } else {
            let mut counts = countmap.into_values().collect_vec();
            counts.sort();
            counts.reverse();
            counts[0] += jokercount;
            get_rank(&counts)
        };
        Self { values, rank, bid }
    }

    fn cmp_vals(&self, other: &Self) -> Ordering {
        for i in 0..5 {
            match u8::cmp(&self.values[i], &other.values[i]) {
                Ordering::Equal => continue,
                x => return x,
            }
        }
        Ordering::Equal
    }
}
impl<const J: u8> PartialEq for Game<J> {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}
impl<const J: u8> Eq for Game<J> {}
impl<const J: u8> PartialOrd for Game<J> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const J: u8> Ord for Game<J> {
    fn cmp(&self, other: &Self) -> Ordering {
        match u8::cmp(&(self.rank as u8), &(other.rank as u8)) {
            Ordering::Equal => self.cmp_vals(other),
            x => x,
        }
    }
}

pub fn part_one(input: &[(&str, usize)]) -> Option<usize> {
    solve::<11>(input)
}
pub fn part_two(input: &[(&str, usize)]) -> Option<usize> {
    solve::<1>(input)
}

pub fn solve<const J: u8>(input: &[(&str, usize)]) -> Option<usize> {
    Some(
        input
            .iter()
            .map(|&(hand, bid)| Game::<J>::new(hand, bid))
            .sorted()
            .enumerate()
            .map(|(i, v)| (i + 1) * v.bid)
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
        assert_eq!(result, Some(6440));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(5905));
    }
}
