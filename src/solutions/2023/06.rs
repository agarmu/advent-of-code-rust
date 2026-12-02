advent_of_code::solution!(2023, 6);
fn parse(input: &str) -> Option<(&str, &str)> {
    let mut lines = input.lines();
    let time = lines.next()?.strip_prefix("Time:")?;
    let dist = lines.next()?.strip_prefix("Distance:")?;
    Some((time, dist))
}

pub fn part_one(&(time, dist): &(&str, &str)) -> Option<u64> {
    let times = time
        .split_ascii_whitespace()
        .map(|x| x.bytes().fold(0u64, |a, x| 10 * a + (x - b'0') as u64));
    let distances = dist
        .split_ascii_whitespace()
        .map(|x| x.bytes().fold(0u64, |a, x| 10 * a + (x - b'0') as u64));
    Some(
        times
            .zip(distances)
            .map(|(x, y)| do_calculation(x, y))
            .product(),
    )
}

#[inline(always)]
fn do_calculation(time: u64, dist: u64) -> u64 {
    let root = (time * time - 4 * dist).isqrt();
    let mut start = (time - root).div_ceil(2);
    if start * (time - start) > dist {
        start -= 1;
    }
    time - 2 * start - 1
}

pub fn part_two(&(time, dist): &(&str, &str)) -> Option<u64> {
    let time = time
        .bytes()
        .filter(|x| x.is_ascii_digit())
        .fold(0u64, |a, x| 10 * a + (x - b'0') as u64);
    let dist = dist
        .bytes()
        .filter(|x| x.is_ascii_digit())
        .fold(0u64, |a, x| 10 * a + (x - b'0') as u64);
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
