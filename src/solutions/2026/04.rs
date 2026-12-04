advent_of_code::solution!(2026, 4);

pub struct Barcodes {
    joined: Vec<u8>,
    line_offsets: Vec<usize>,
}

pub fn parse(input: &str) -> Barcodes {
    let mut joined = Vec::with_capacity(input.len());
    let mut line_offsets = vec![0];
    for byte in input.bytes() {
        match byte {
            b'\n' => line_offsets.push(joined.len()),
            b if b.is_ascii_whitespace() => (),
            _ => joined.push(color_mask(byte)),
        }
    }
    if !input.is_empty() && !input.ends_with('\n') {
        line_offsets.push(joined.len());
    }
    Barcodes {
        joined,
        line_offsets,
    }
}

fn color_mask(byte: u8) -> u8 {
    const MASKS: [u8; 256] = {
        let mut masks = [0; 256];
        masks[b'r' as usize] = 1;
        masks[b'o' as usize] = 2;
        masks[b'y' as usize] = 4;
        masks[b'g' as usize] = 8;
        masks[b'b' as usize] = 16;
        masks[b'v' as usize] = 32;
        masks
    };
    MASKS[byte as usize]
}

pub fn part_one(input: &Barcodes) -> Option<u64> {
    Some(
        input
            .line_offsets
            .array_windows()
            .map(|&[start, end]| row_period(&input.joined[start..], end - start) as u64)
            .sum(),
    )
}

pub fn part_two(input: &Barcodes) -> Option<u64> {
    Some(min_period(&input.joined) as u64)
}

fn min_period(barcode: &[u8]) -> usize {
    for period in 1..barcode.len() {
        // Only columns with a second position can contain conflicting colors.
        let repeated = period.min(barcode.len() - period);
        if (0..repeated).all(|start| {
            let mut seen = 0u8;
            barcode[start..].iter().step_by(period).all(|&color| {
                seen |= color;
                seen.count_ones() <= 1
            })
        }) {
            return period;
        }
    }
    barcode.len().max(1)
}

fn row_period(tail: &[u8], len: usize) -> usize {
    if !(1..=8).contains(&len) {
        return min_period(&tail[..len]);
    }
    let Some(bytes) = tail.first_chunk() else {
        return min_period(&tail[..len]);
    };
    // Discard bytes from the next row. Zero padding acts as wildcards.
    let row = u64::from_le_bytes(*bytes) << (8 * (8 - len));
    let fold = |word: u64, distance: usize| word | (word >> (8 * distance));
    let fits = |word: u64| word.to_le_bytes().iter().all(|c| c.count_ones() <= 1);
    let four = fold(row, 4);
    let two = fold(four, 2);
    if fits(fold(two, 1)) {
        return 1;
    }
    if fits(two) {
        return 2;
    }
    if fits(fold(fold(row, 3), 3)) {
        return 3;
    }
    if fits(four) {
        return 4;
    }
    (5..8).find(|&p| fits(fold(row, p))).unwrap_or(8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::example;

    #[test]
    fn test_part_one() {
        let result = example!(part_one);
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = example!(part_two, 2);
        assert_eq!(result, Some(16));
    }
}
