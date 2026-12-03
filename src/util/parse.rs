use std::marker::PhantomData;

pub trait FromDigits {
    fn from_digits(digits: &[u8], negative: bool) -> Self;
}

impl FromDigits for u64 {
    #[inline]
    fn from_digits(digits: &[u8], _: bool) -> Self {
        digits.iter().fold(0, |n, &b| n * 10 + (b - b'0') as u64)
    }
}

impl FromDigits for i64 {
    #[inline]
    fn from_digits(digits: &[u8], negative: bool) -> Self {
        let n = u64::from_digits(digits, false) as i64;
        if negative { -n } else { n }
    }
}

pub struct NumIter<'a, T> {
    rest: &'a [u8],
    /* just for nice tracking purposes */
    _num: PhantomData<T>,
}

impl<'a, T: FromDigits> NumIter<'a, T> {
    #[inline]
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            rest: bytes,
            _num: PhantomData,
        }
    }

    #[inline]
    fn num_at(&self, start: usize, end: usize) -> T {
        let negative = start >= 1
            && self.rest[start - 1] == b'-'
            && (start < 2 || !self.rest[start - 2].is_ascii_digit());
        T::from_digits(&self.rest[start..end], negative)
    }
}

impl<T: FromDigits> Iterator for NumIter<'_, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        let start = self.rest.iter().position(u8::is_ascii_digit)?;
        let end = start
            + self.rest[start..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
        let num = self.num_at(start, end);
        self.rest = self.rest.get(end + 1..).unwrap_or_default();
        Some(num)
    }
}

impl<T: FromDigits> DoubleEndedIterator for NumIter<'_, T> {
    #[inline]
    fn next_back(&mut self) -> Option<T> {
        let end = self.rest.iter().rposition(u8::is_ascii_digit)? + 1;
        let start = end
            - self.rest[..end]
                .iter()
                .rev()
                .take_while(|b| b.is_ascii_digit())
                .count();
        let num = self.num_at(start, end);
        self.rest = &self.rest[..start];
        Some(num)
    }
}

pub trait ParseExt {
    fn unsigned(&self) -> u64;
    fn signed(&self) -> i64;
    fn iter_unsigned(&self) -> NumIter<'_, u64>;
    fn iter_signed(&self) -> NumIter<'_, i64>;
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
    fn iter_unsigned(&self) -> NumIter<'_, u64> {
        NumIter::new(self.as_ref())
    }

    #[inline]
    fn iter_signed(&self) -> NumIter<'_, i64> {
        NumIter::new(self.as_ref())
    }
}
