advent_of_code::solution!(2023, 6);
fn parse(input: &str) -> Option<(&str, &str)> {
    let mut lines = input.lines();
    let time = lines.next()?.strip_prefix("Time:")?;
    let dist = lines.next()?.strip_prefix("Distance:")?;
    Some((time, dist))
}

const DELTA: f32 = 0.001;
pub fn part_one(&(time, dist): &(&str, &str)) -> Option<u32> {
    let times = time
        .split_ascii_whitespace()
        .map(|x| x.bytes().fold(0.0f32, |a, x| 10.0 * a + (x - b'0') as f32));
    let distances = dist
        .split_ascii_whitespace()
        .map(|x| x.bytes().fold(0.0f32, |a, x| 10.0 * a + (x - b'0') as f32));
    Some(
        times
            .zip(distances)
            .map(|(x, y)| do_calculation(x, y))
            .product(),
    )
}

#[inline(always)]
fn do_calculation(time: f32, dist: f32) -> u32 {
    let disc = time * time - 4.0 * dist;
    let disc = disc.sqrt() / 2.0;
    let min = (f32::max(0.0, time / 2.0 - disc) + DELTA + 0.5) as u32;
    let max = (f32::min(time, time / 2.0 + disc) - DELTA) as u32;
    max - min + 1
}

pub fn part_two(&(time, dist): &(&str, &str)) -> Option<u32> {
    let time = time
        .bytes()
        .filter(|x| x.is_ascii_digit())
        .fold(0.0f32, |a, x| 10.0 * a + (x - b'0') as f32);
    let dist = dist
        .bytes()
        .filter(|x| x.is_ascii_digit())
        .fold(0.0f32, |a, x| 10.0 * a + (x - b'0') as f32);
    Some(do_calculation(time, dist))
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(288));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(71503));
    }
}
