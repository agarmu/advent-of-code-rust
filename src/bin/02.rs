use itertools::Itertools;

advent_of_code::solution!(2);

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn dist_to_next(&self, next: Color) -> u64 {
        let (from, to) = (*self as u64, next as u64);
        if to > from { to - from } else { 6 - from + to }
    }
}

impl TryFrom<char> for Color {
    type Error = &'static str;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => Err("invalid character")?,
        })
    }
}

fn parse(input: &str) -> Result<Vec<Color>, &'static str> {
    input.trim().chars().map(Color::try_from).collect()
}

fn total_distance(program: impl Iterator<Item = Color>) -> Option<u64> {
    std::iter::once(Color::Red)
        .chain(program)
        .tuple_windows()
        .map(|(x, y)| x.dist_to_next(y))
        .sum1()
}

pub fn part_one(input: &[Color]) -> Option<u64> {
    total_distance(input.iter().copied())
}

pub fn part_two(input: &[Color]) -> Option<u64> {
    use Color::*;
    let counts = input.iter().fold([0usize; 6], |mut counts, &c| {
        counts[c as usize] += 1;
        counts
    });

    let rearranged = [Red, Violet, Blue, Green, Yellow, Orange]
        .into_iter()
        .flat_map(|c| std::iter::repeat_n(c, counts[c as usize]));
    total_distance(rearranged)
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
