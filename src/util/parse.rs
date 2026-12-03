#[inline]
fn digit(b: u8) -> Option<u64> {
    let d = b.wrapping_sub(b'0');
    (d < 10).then_some(d as u64)
}

#[inline]
fn finish(mut n: u64, bytes: &mut impl Iterator<Item = u8>) -> u64 {
    for d in bytes.map_while(digit) {
        n = n * 10 + d;
    }
    n
}

fn next_unsigned(bytes: &mut impl Iterator<Item = u8>) -> Option<u64> {
    let first = bytes.find_map(digit)?;
    Some(finish(first, bytes))
}

fn next_signed(bytes: &mut impl Iterator<Item = u8>) -> Option<i64> {
    loop {
        let b = bytes.next()?;
        if b == b'-' {
            if let Some(d) = bytes.next().and_then(digit) {
                return Some(-(finish(d, bytes) as i64));
            }
        } else if let Some(d) = digit(b) {
            return Some(finish(d, bytes) as i64);
        }
    }
}

pub trait ParseExt {
    fn unsigned(&self) -> u64;
    fn signed(&self) -> i64;
    fn iter_unsigned(&self) -> impl Iterator<Item = u64>;
    fn iter_signed(&self) -> impl Iterator<Item = i64>;
}

impl<S: AsRef<[u8]> + ?Sized> ParseExt for S {
    #[inline]
    fn unsigned(&self) -> u64 {
        self.iter_unsigned()
            .next()
            .expect("no unsigned integer found")
    }

    #[inline]
    fn signed(&self) -> i64 {
        self.iter_signed().next().expect("no signed integer found")
    }

    #[inline]
    fn iter_unsigned(&self) -> impl Iterator<Item = u64> {
        let mut bytes = self.as_ref().iter().copied();
        std::iter::from_fn(move || next_unsigned(&mut bytes))
    }

    #[inline]
    fn iter_signed(&self) -> impl Iterator<Item = i64> {
        let mut bytes = self.as_ref().iter().copied();
        std::iter::from_fn(move || next_signed(&mut bytes))
    }
}
