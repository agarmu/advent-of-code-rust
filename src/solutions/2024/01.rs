advent_of_code::solution!(2024, 1);

use hashbrown::HashMap;

fn parse(input: &str) -> Option<(Vec<i64>, Vec<i64>)> {
    let (l, r): (Vec<_>, Vec<_>) = input
        .lines()
        .map(|x| -> (i64, i64) {
            let mut s = x.split_whitespace();
            let l = s.next().unwrap().parse::<i64>().unwrap();
            let r = s.next().unwrap().parse::<i64>().unwrap();
            (l, r)
        })
        .unzip();
    Some((l, r))
}

#[must_use]
pub fn part_one(input: &(Vec<i64>, Vec<i64>)) -> Option<i64> {
    let (mut left, mut right) = input.clone();
    left.sort_unstable();
    right.sort_unstable();
    Some(
        left.iter()
            .zip(right.iter())
            .map(|(x, y)| x.abs_diff(*y) as i64)
            .sum(),
    )
}

#[must_use]
pub fn part_two((left, right): &(Vec<i64>, Vec<i64>)) -> Option<i64> {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for &x in right {
        *counts.entry(x).or_insert(0) += 1;
    }
    Some(
        left.iter()
            .filter_map(|x| counts.get(x).map(|q| x * (*q)))
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;
    use pretty_assertions::assert_eq;
    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(31));
    }
}
