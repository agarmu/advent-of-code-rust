use std::collections::VecDeque;

use advent_of_code::util::Vec2;
use bit_vec::BitVec;
use itertools::Itertools;
use partitions::PartitionVec;

advent_of_code::solution!(2024, 18);

use advent_of_code::util::ParseExt;

const GRID_SIZE: usize = 71;

fn parse_heatmap(order: impl Iterator<Item = Vec2<i64>>, width: usize, height: usize) -> Vec<i64> {
    let mut h = vec![i64::MAX; width * height];
    let size = Vec2::new(width as i64, height as i64);
    for (i, v) in order.enumerate() {
        h[vec_to_idx(v, size)] = i as i64 + 1;
    }
    h
}

fn parse(input: &str) -> Option<Vec<Vec2<i64>>> {
    input
        .trim()
        .lines()
        .map(|l| {
            let (x, y) = l.iter_signed().collect_tuple()?;
            Some(Vec2::new(x, y))
        })
        .collect()
}

const fn out_of_bounds(v: Vec2<i64>, size: Vec2<i64>) -> bool {
    v.x < 0 || v.x >= size.x || v.y < 0 || v.y >= size.y
}

#[inline]
fn part_one_inner(order: &[Vec2<i64>], width: usize, height: usize, max_level: i64) -> Option<usize> {
    let blocks = parse_heatmap(order.iter().copied(), width, height);
    bfs(&blocks, width, height, max_level)
}

pub fn part_one(input: &[Vec2<i64>]) -> Option<usize> {
    part_one_inner(input, GRID_SIZE, GRID_SIZE, 1024)
}

const fn vec_to_idx(v: Vec2<i64>, size: Vec2<i64>) -> usize {
    (v.x * size.y + v.y) as usize
}

#[inline]
fn bfs(blocks: &[i64], width: usize, height: usize, max_level: i64) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back(Vec2::new(0, 0));
    let mut visited = BitVec::from_elem(width * height, false);
    let target = Vec2::new(width as i64 - 1, height as i64 - 1);
    let size = Vec2::new(width as i64, height as i64);
    for level in 1..(width * height) {
        let l = queue.len();
        for _ in 0..l {
            let u = queue.pop_front()?;
            for dir in &Vec2::<i64>::CARDINALS {
                let v = u + *dir;
                if v == target {
                    return Some(level);
                } else if out_of_bounds(v, size) {
                    continue;
                }
                let idx = vec_to_idx(v, Vec2::new(width as i64, height as i64));
                if visited[idx] || blocks[idx] <= max_level {
                    continue;
                }
                queue.push_back(v);
                visited.set(idx, true);
            }
        }
    }
    None
}

#[inline]
fn join_at_locus(
    locus: Vec2<i64>,
    connected_components: &mut PartitionVec<()>,
    size: Vec2<i64>,
    heatmap: &BitVec,
) {
    let idx = vec_to_idx(locus, size);
    if heatmap[idx] {
        return; // i am blocked :(
    }
    for dir in Vec2::<i64>::CARDINALS {
        let adj = locus + dir;
        let adj_idx = vec_to_idx(adj, size);
        if out_of_bounds(adj, size) || heatmap[adj_idx] {
            continue; // neighbor is blocked :(
        }
        connected_components.union(idx, adj_idx);
    }
}

fn part_two_inner(order: &[Vec2<i64>], width: usize, height: usize) -> Option<String> {
    let size = Vec2::new(width as i64, height as i64);
    let mut disjoint_set = (0..width * height).map(|_| ()).collect::<PartitionVec<()>>();
    let mut heatmap = BitVec::from_elem(width * height, false);
    for x in order {
        heatmap.set(vec_to_idx(*x, size), true);
    }

    // compute connected components
    // with all blocks
    for x in 0..width {
        for y in 0..height {
            join_at_locus(
                Vec2::new(x as i64, y as i64),
                &mut disjoint_set,
                size,
                &heatmap,
            );
        }
    }
    // remove blocks one by one
    let start_idx = vec_to_idx(Vec2::new(0, 0), size);
    let target_idx = vec_to_idx(size - Vec2::new(1, 1), size);

    for j in (0..order.len()).rev() {
        heatmap.set(vec_to_idx(order[j], size), false);
        join_at_locus(order[j], &mut disjoint_set, size, &heatmap);
        if disjoint_set.same_set(start_idx, target_idx) {
            return Some(format!("{},{}", order[j].x, order[j].y));
        }
    }
    None
}

pub fn part_two(input: &[Vec2<i64>]) -> Option<String> {
    part_two_inner(input, GRID_SIZE, GRID_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", YEAR, DAY);
        let result = part_one_inner(&parse(&input).unwrap(), 7, 7, 12);
        assert_eq!(result, Some(22));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", YEAR, DAY);
        let result = part_two_inner(&parse(&input).unwrap(), 7, 7);
        assert_eq!(result, Some("6,1".to_owned()));
    }
}
