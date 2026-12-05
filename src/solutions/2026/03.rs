advent_of_code::solution!(2026, 3);

const MAX_DIMENSION: usize = 256;

// The extra zero word lets a 64-bit window cross the end of the last word.
#[derive(Clone, Copy, Default)]
struct BitLine([u64; MAX_DIMENSION / 64 + 1]);

impl BitLine {
    fn set(&mut self, bit: usize) {
        self.0[bit / 64] |= 1 << (bit % 64);
    }

    #[inline]
    unsafe fn window(&self, start: usize) -> u64 {
        let word = start / 64;
        let shift = start % 64;
        // SAFETY: callers keep start below MAX_DIMENSION, and BitLine has a zero sentinel.
        unsafe {
            (*self.0.get_unchecked(word) >> shift)
                | ((*self.0.get_unchecked(word + 1) << 1) << (63 - shift))
        }
    }
}

pub struct Grid {
    width: usize,
    height: usize,
    trees: Box<[(u8, u8)]>,
}

pub fn parse(input: &str) -> Option<Grid> {
    let mut lines = input.lines();
    let first = lines.next()?;
    let width = first.len();
    if width > MAX_DIMENSION {
        return None;
    }

    let mut height = 0;
    // heuristic capacity based on ~10% sparsity
    let mut trees = Vec::with_capacity(input.len() / 10);
    for (y, row) in std::iter::once(first).chain(lines).enumerate() {
        if row.len() != width || y >= MAX_DIMENSION {
            return None;
        }
        height = y + 1;
        for (x, _) in row.match_indices('#') {
            trees.push((x as u8, y as u8));
        }
    }

    Some(Grid {
        width,
        height,
        trees: trees.into_boxed_slice(),
    })
}

#[inline]
fn count_squares(grid: &Grid, allow_tilt: bool) -> u64 {
    let mut rows = [BitLine::default(); MAX_DIMENSION];
    let mut cols = [BitLine::default(); MAX_DIMENSION];
    let mut diagonals = [BitLine::default(); 2 * MAX_DIMENSION];

    for &(x, y) in &grid.trees {
        let (x, y) = (usize::from(x), usize::from(y));
        rows[y].set(x);
        cols[x].set(y);
        diagonals[x + grid.height - y].set(x);
    }

    let mut count = 0;
    for &(x, y) in &grid.trees {
        let (x, y) = (usize::from(x), usize::from(y));
        let max_step = (grid.width - x - 1).min(grid.height - y - 1);

        // Each 64-bit window tests 64 consecutive values of the rightward step.
        for step in (1..=max_step).step_by(64) {
            let max_tilt = if allow_tilt {
                x.min(grid.height - y - step - 1)
            } else {
                0
            };

            for tilt in 0..=max_tilt {
                let left_x = x - tilt;
                let right_y = y + tilt;
                let diagonal = left_x + grid.height - right_y;

                // SAFETY: parse ensures x < width, y < height, and both <= MAX_DIMENSION.
                // step and tilt keep all indices and window starts in bounds.
                let matches = unsafe {
                    rows.get_unchecked(right_y).window(x + step)
                        & cols.get_unchecked(left_x).window(y + step)
                        & diagonals.get_unchecked(diagonal).window(left_x + step)
                };
                count += u64::from(matches.count_ones());
            }
        }
    }

    count
}

pub fn part_one(grid: &Grid) -> Option<u64> {
    Some(count_squares(grid, false))
}

pub fn part_two(grid: &Grid) -> Option<u64> {
    Some(count_squares(grid, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two);
        assert_eq!(result, Some(6));
    }
}
