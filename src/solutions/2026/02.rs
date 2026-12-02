advent_of_code::solution!(2026, 2);

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, bytemuck::CheckedBitPattern, bytemuck::NoUninit)]
pub enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

impl Color {
    fn index(self) -> u64 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn dist_to_next(self, next: Color) -> u64 {
        let (from, to) = (self.index(), next.index());
        if to > from { to - from } else { 6 - from + to }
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

fn parse(input: &str) -> Result<&[Color], &'static str> {
    let bytes = input.trim().as_bytes();
    bytemuck::checked::try_cast_slice(bytes).map_err(|_| "invalid character")
}

pub fn part_one(input: &[Color]) -> Option<u64> {
    let last = input.last()?;
    let wraps = (input[0] == Color::Red) as usize
        + input
            .windows(2)
            .filter(|w| w[1].index() <= w[0].index())
            .count();
    Some(last.index() + 6 * wraps as u64)
}

pub fn part_two(input: &[Color]) -> Option<u64> {
    use Color::*;
    /* really annoying cast but is needed for rustc to emit as memchr() that looks at one word
     * at a time instead of one byte at a time
     */
    let bytes: &[u8] = bytemuck::cast_slice(input);
    let v_min = [Orange, Yellow, Green, Blue, Violet, Red]
        .into_iter()
        .find(|&c| bytes.contains(&(c as u8)))?;
    Some(6 * (input.len() as u64 - 1) + Red.dist_to_next(v_min))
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
