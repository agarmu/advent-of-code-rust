advent_of_code::solution!(2026, 2);

use std::hint::select_unpredictable;

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Color {
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Red = 6,
}

impl Color {
    #[inline]
    fn from_byte(b: u8) -> Self {
        /*
         * beyond ugly. but somehow this is the only way to get rustc to not turn it
         * into a match {  }; this allows for vectorization!
         */
        let mut c = Self::Red;
        c = select_unpredictable(b == b'o', Self::Orange, c);
        c = select_unpredictable(b == b'y', Self::Yellow, c);
        c = select_unpredictable(b == b'g', Self::Green, c);
        c = select_unpredictable(b == b'b', Self::Blue, c);
        c = select_unpredictable(b == b'v', Self::Violet, c);
        c
    }

    #[inline]
    fn dist_to_next(self, next: Color) -> u8 {
        let (from, to) = (self as u8, next as u8);
        if to > from { to - from } else { 6 + to - from }
    }
}

fn parse(input: &str) -> Box<[Color]> {
    let bytes = input.as_bytes().trim_ascii();
    let mut out = Vec::with_capacity(bytes.len() + 1);
    out.push(Color::Red);
    out.extend(bytes.iter().map(|&b| Color::from_byte(b)));
    out.into_boxed_slice()
}

pub fn part_one(input: &[Color]) -> u32 {
    input
        .array_windows()
        .map(|&[from, to]| from.dist_to_next(to) as u32)
        .sum()
}

pub fn part_two(input: &[Color]) -> u32 {
    use Color::*;
    // len = 1 is invalid bc we added a 'red' at the beginning
    if input.len() < 2 {
        return 0;
    }
    let v_min = [Orange, Yellow, Green, Blue, Violet, Red]
        .into_iter()
        .find(|c| input.contains(c))
        .unwrap();
    6 * (input.len() as u32 - 2) + v_min as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, 23);
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, 103);
    }
}
