use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(2023, 14);

fn parse(x: &str) -> Option<Vec<Vec<u8>>> {
    Some(x.lines().map(|y| y.bytes().collect_vec()).collect_vec())
}

pub fn up(data: &mut Vec<Vec<u8>>, height: usize, width: usize) {
    for x in 0..width {
        for mut y in 0..height {
            if data[y][x] != b'O' { continue; }
            data[y][x] = b'.';
            while y < height && data[y][x] == b'.' {
                y = y.wrapping_sub(1);
            }
            y = y.wrapping_add(1);
            data[y][x] = b'O';
        }
    }
}

pub fn down(data: &mut Vec<Vec<u8>>, height: usize, width: usize) {
    for x in 0..width {
        for mut y in (0..height).rev() {
            if data[y][x] != b'O' { continue; }
            data[y][x] = b'.';
            while y < height && data[y][x] == b'.' {
                y += 1;
            }
            y-= 1;
            data[y][x] = b'O';
        }
    }
}

pub fn left(data: &mut Vec<Vec<u8>>, height: usize, width: usize) {
    for y in 0..height {
        for mut x in 0..width {
            if data[y][x] != b'O' { continue; }
            data[y][x] = b'.';
            while x < width && data[y][x] == b'.' {
                x = x.wrapping_sub(1);
            }
            x = x.wrapping_add(1);
            data[y][x] = b'O';
        }
    }
}

pub fn right(data: &mut Vec<Vec<u8>>, height: usize, width: usize) {
    for y in 0..height {
        for mut x in (0..width).rev() {
            if data[y][x] != b'O' { continue; }
            data[y][x] = b'.';
            while x < width && data[y][x] == b'.' {
                x += 1;
            }
            x -= 1;
            data[y][x] = b'O';
        }
    }
}
pub fn score(data: &Vec<Vec<u8>>) -> usize {
    data.iter().enumerate().map(|(y, l)| {
        l.iter().filter(|x| **x == b'O').count() * (data.len() - y)
    }).sum()
}


pub fn part_one(input: &[Vec<u8>]) -> Option<usize> {
    let mut data = input.to_vec();
    let width = data[0].len();
    let height = data.len();
    up(&mut data, height, width);
    Some(score(&data))
}

pub fn part_two(input: &[Vec<u8>]) -> Option<usize> {
    let mut data = input.to_vec();
    let mut states = HashMap::<Vec<Vec<u8>>, usize>::new();
    let mut scores = Vec::with_capacity(1000);
    let width = data[0].len();
    let height = data.len();
    let (start, end) = loop {
        for f in [up, left, down, right] {
            f(&mut data, height, width);
        }
        scores.push(score(&data));
        if let Some(previous) = states.insert(data.clone(), states.len()) {
            break (previous, states.len());
        }
    };
    Some(scores[start + (1000000000 - 1 - start) % (end - start)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(136));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(64));
    }
}
