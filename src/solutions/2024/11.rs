use hashbrown::HashMap;

advent_of_code::solution!(2024, 11);

fn parse(input: &str) -> Option<Vec<u64>> {
    input
        .split_whitespace()
        .map(|x| x.parse().ok())
        .collect()
}

fn total_length(x: u64, n: u64, memo: &mut HashMap<(u64, u64), u64>) -> u64 {
    let s = x.to_string();
    let k = memo.get(&(x, n)).cloned();
    k.map_or_else(
        || {
            if n == 0 {
                1
            } else if x == 0 {
                let m = total_length(1, n - 1, memo);
                memo.insert((x, n), m);
                m
            } else if s.len() % 2 == 0 {
                let r = s[(s.len() / 2)..].parse().unwrap();
                let l = s[0..(s.len() / 2)].parse().unwrap();
                let m = total_length(l, n - 1, memo) + total_length(r, n - 1, memo);
                memo.insert((x, n), m);
                m
            } else {
                let m = total_length(x * 2024, n - 1, memo);
                memo.insert((x, n), m);
                m
            }
        },
        |v| v,
    )
}
pub fn part_one(input: &[u64]) -> Option<u64> {
    let mut memo = HashMap::new();
    Some(input.iter().map(|x| total_length(*x, 25, &mut memo)).sum())
}

pub fn part_two(input: &[u64]) -> Option<u64> {
    let mut memo = HashMap::new();
    Some(input.iter().map(|x| total_length(*x, 75, &mut memo)).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(55312));
    }
}
