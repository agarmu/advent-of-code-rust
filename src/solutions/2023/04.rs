advent_of_code::solution!(2023, 4);

type B = Vec<u32>;

fn get_count(line: &str, buffer: &mut B) -> usize {
    buffer.clear();
    let (_, u) = line.split_once(':').unwrap();
    let (before, after) = u.split_once('|').unwrap();
    buffer.extend(before.split_ascii_whitespace().map(fast_string_parse));
    after
        .split_ascii_whitespace()
        .map(fast_string_parse)
        .fold(0, |i, x| if buffer.contains(&x) { i + 1 } else { i })
}

#[inline(always)]
fn fast_string_parse(x: &str) -> u32 {
    let mut ans = 0;
    for i in x.bytes() {
        ans = ans * 10 + (i - b'0') as u32;
    }
    ans
}
fn parse(input: &str) -> Option<Vec<usize>> {
    let mut buffer = B::with_capacity(20);
    Some(input.lines().map(|x| get_count(x, &mut buffer)).collect())
}

pub fn part_one(input: &[usize]) -> Option<u32> {
    Some(
        input
            .iter()
            .map(|&c| {
                if c > 0 {
                    1 << (c - 1)
                } else {
                    0
                }
            })
            .sum(),
    )
}

pub fn part_two(input: &[usize]) -> Option<u32> {
    let mut count = vec![1u32; input.len()];
    for i in 0..input.len() {
        let c = input[i];
        // the next several get incremented by value of count[i];
        let amt = count[i];
        for j in 1..=c {
            count[i + j] += amt;
        }
    }
    Some(count.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(13));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(30));
    }
}
