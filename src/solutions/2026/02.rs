use itertools::Itertools;

advent_of_code::solution!(2026, 2);

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const DIST: [[u64; 6]; 6] = {
    let mut lut = [[0; 6]; 6];
    let mut from = 0;
    while from < 6 {
        let mut to = 0;
        while to < 6 {
            lut[from][to] = if to > from { to - from } else { 6 - from + to } as u64;
            to += 1;
        }
        from += 1;
    }
    lut
};

impl Color {
    fn dist_to_next(self, next: Color) -> u64 {
        DIST[self as usize][next as usize]
    }
}

impl TryFrom<u8> for Color {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => unreachable!(),
        })
    }
}

fn parse(input: &str) -> Result<Vec<Color>, &'static str> {
    Ok(input.trim().bytes().map(|b| Color::try_from(b).unwrap()).collect())
}

pub fn part_one(input: &[Color]) -> Option<u64> {
    std::iter::once(Color::Red)
        .chain(input.iter().copied())
        .tuple_windows()
        .map(|(x, y)| x.dist_to_next(y))
        .sum1()
}

pub fn part_two(input: &[Color]) -> Option<u64> {
    use Color::*;
    let bytes = unsafe { std::slice::from_raw_parts(input.as_ptr().cast::<u8>(), input.len()) };
    let count = |c: Color| bytecount::count(bytes, c as u8) as u64;

    let (_, dist) = [Red, Violet, Blue, Green, Yellow, Orange]
        .into_iter()
        .map(|c: Color| (c, count(c)))
        .filter(|&(_, n)| n > 0)
        .fold((Red, 0), |(at, dist), (c, n)| {
            (c, dist + at.dist_to_next(c) + (n - 1) * c.dist_to_next(c))
        });
    Some(dist)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(103));
    }
}
