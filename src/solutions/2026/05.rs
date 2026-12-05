advent_of_code::solution!(2026, 5);

use hashbrown::HashSet;

pub(crate) enum Button {
    Val(u8),
    Mul(u8),
    Div(u8),
    Sed(u8, u8),
    Oct,
    Bksp,
}

impl TryFrom<&[u8]> for Button {
    type Error = ();
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        use Button::*;
        Ok(match value {
            [b'[', x, b']'] if x.is_ascii_digit() => Val(*x - b'0'),
            [b'[', b'*', x, b']'] if x.is_ascii_digit() => Mul(*x - b'0'),
            [b'[', b'/', x, b']'] if x.is_ascii_digit() => Div(*x - b'0'),
            [b'[', x, b'-', b'>', y, b']'] if x.is_ascii_digit() && y.is_ascii_digit() => {
                Sed(*x - b'0', *y - b'0')
            }
            [b'[', b'o', b'c', b't', b']'] => Oct,
            [b'[', b'b', b'k', b's', b'p', b']'] => Bksp,
            _ => Err(())?,
        })
    }
}

fn parse(input: &str) -> Result<Box<[Button]>, ()> {
    input
        .split_whitespace()
        .map(|x| Button::try_from(x.as_bytes()))
        .collect()
}

const LIMIT: usize = 9999;

impl Button {
    fn press_each<const DIGITS: u32>(&self, values: &[u32], insert: impl FnMut(u32)) {
        use Button::*;
        match *self {
            Val(a) => each(values, insert, |v| v * 10 + u32::from(a)),
            Mul(a) => each(values, insert, |v| v * u32::from(a)),
            Div(a) => each(values, insert, |v| v / u32::from(a.max(1))),
            Sed(a, b) => each(values, insert, |v| {
                replace_digit::<DIGITS>(v, a.into(), b.into())
            }),
            Oct => each(values, insert, octal::<DIGITS>),
            Bksp => each(values, insert, |v| v / 10),
        }
    }
}

fn each(values: &[u32], mut insert: impl FnMut(u32), press: impl Fn(u32) -> u32) {
    for chunk in values.chunks(64) {
        let mut pressed = [0; 64];
        for (next, &v) in pressed.iter_mut().zip(chunk) {
            *next = press(v);
        }
        pressed[..chunk.len()].iter().for_each(|&next| insert(next));
    }
}

fn replace_digit<const DIGITS: u32>(v: u32, from: u32, to: u32) -> u32 {
    (0..DIGITS)
        .map(|i| 10u32.pow(i))
        .filter(|&place| (place == 1 || v >= place) && v / place % 10 == from)
        .fold(v, |acc, place| acc + to * place - from * place)
}

fn octal<const DIGITS: u32>(v: u32) -> u32 {
    (0..=DIGITS)
        .map(|i| (v >> (3 * i) & 7) * 10u32.pow(i))
        .sum()
}

pub fn part_one(input: &[Button]) -> Option<u64> {
    let mut seen: HashSet<u32> = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..3 {
        let mut next = Vec::new();
        for button in input {
            button.press_each::<10>(&frontier, |v| {
                if seen.insert(v) {
                    next.push(v);
                }
            });
        }
        frontier = next;
    }
    Some(seen.into_iter().map(u64::from).sum())
}

pub fn part_two(input: &[Button]) -> Option<u64> {
    let mut seen = [false; LIMIT + 1];
    let mut queue = [0; LIMIT + 1];
    seen[0] = true;
    let (mut start, mut len, mut sum) = (0, 1, 0);
    while start < len {
        let (old, new) = queue.split_at_mut(len);
        let mut added = 0;
        for button in input {
            button.press_each::<4>(&old[start..], |next| {
                let next = if next as usize <= LIMIT { next } else { 0 };
                let fresh = !seen[next as usize];
                seen[next as usize] = true;
                if let Some(slot) = new.get_mut(added) {
                    *slot = next;
                }
                added += usize::from(fresh);
                sum += u64::from(fresh) * u64::from(next);
            });
        }
        (start, len) = (len, len + added);
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(35332647));
    }
}
