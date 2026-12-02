use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use itertools::Itertools;

advent_of_code::solution!(2024, 9);

fn parse(input: &str) -> Option<Vec<usize>> {
    Some(input.trim().bytes().map(|b| (b - b'0') as usize).collect())
}

fn blocks(sizes: &[usize]) -> (Vec<Option<u16>>, VecDeque<usize>) {
    let mut v = Vec::with_capacity(100_000);

    let mut i = 0;
    let mut queue = VecDeque::new();

    for (id, &size) in sizes.iter().enumerate() {
        if id % 2 != 0 {
            for u in 0..size {
                queue.push_back(i + u);
                v.push(None);
            }
        } else {
            let id = (id / 2) as u16;
            v.reserve(size);
            for _ in 0..size {
                v.push(Some(id));
            }
        }
        i += size;
    }

    (v, queue)
}

pub fn part_one(input: &[usize]) -> Option<usize> {
    let (mut v, mut q) = blocks(input);

    for j in (0..v.len()).rev() {
        if v[j].is_none() {
            continue;
        }

        let Some(next_free) = q.pop_front() else {
            break;
        };
        if j <= next_free {
            break;
        }

        v.swap(j, next_free);
    }

    Some(
        v.iter()
            .enumerate()
            .map(|(i, v)| (v.unwrap_or(0) as usize) * i)
            .sum(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct File {
    idx: usize,
    id: usize,
    size: usize,
}

impl File {
    const fn checksum(&self) -> usize {
        let end = self.idx + self.size;
        let e = end * end.overflowing_sub(1).0;
        let s = self.idx * self.idx.overflowing_sub(1).0;
        ((e - s) / 2) * self.id
    }
}

impl PartialOrd for File {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.idx.cmp(&other.idx))
    }
}

impl Ord for File {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.idx.cmp(&other.idx)
    }
}

fn files(sizes: &[usize]) -> (Vec<File>, [BinaryHeap<Reverse<usize>>; 10]) {
    let mut v = Vec::with_capacity(100_000);

    let mut idx = 0;
    let mut free_space = std::array::from_fn(|_| BinaryHeap::new());

    for (id, &size) in sizes.iter().enumerate() {
        if id % 2 != 0 {
            free_space[size].push(Reverse(idx));
        } else {
            let id = id / 2;
            v.push(File { idx, id, size });
        }
        idx += size;
    }

    (v, free_space)
}

pub fn part_two(input: &[usize]) -> Option<usize> {
    let (mut files, mut free_space) = files(input);

    for j in (0..files.len()).rev() {
        let size = files[j].size;

        let Some((interval_size, interval_idx)) = free_space
            .iter()
            .enumerate()
            .flat_map(|(sz, h)| Some((sz, h.peek()?.0)))
            .filter(|(sz, idx)| *sz >= files[j].size && *idx < files[j].idx)
            .sorted_by_key(|(_, idx)| *idx)
            .next()
        else {
            continue;
        };
        // remove that interval
        free_space[interval_size].pop();

        // move file
        files[j].idx = interval_idx;

        let size_left = interval_size - size;
        let interval_idx_new = interval_idx + size;
        if size_left >= 1 {
            free_space[size_left].push(Reverse(interval_idx_new));
        }
    }
    Some(files.iter().map(File::checksum).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;
    use itertools::Itertools;
    use pretty_assertions::assert_eq;

    fn get_lst(v: &[Option<u16>]) -> String {
        v.iter()
            .map(|x| x.map(|x| x.to_string()).unwrap_or_else(|| ".".to_owned()))
            .join("")
    }
    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(1928));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(2858));
    }

    #[test]
    fn test_parse() {
        let d = &advent_of_code::template::read_file("examples", YEAR, DAY);
        let p = blocks(&parse(d).unwrap());
        let q = get_lst(&p.0);
        assert_eq!(q, "00...111...2...333.44.5555.6666.777.888899");
    }
}
