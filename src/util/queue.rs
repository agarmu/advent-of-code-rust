pub struct Queue<T, const N: usize> {
    buf: [T; N],
    head: usize,
    tail: usize,
}

impl<T: Copy + Default, const N: usize> Queue<T, N> {
    const MASK: usize = {
        assert!(N.is_power_of_two(), "queue capacity must be a power of two");
        N - 1
    };

    #[inline]
    pub fn new() -> Self {
        Self {
            buf: [T::default(); N],
            head: 0,
            tail: 0,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.tail.wrapping_sub(self.head)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    #[inline]
    pub fn push(&mut self, value: T) {
        self.push_if(value, true);
    }

    #[inline]
    pub fn push_if(&mut self, value: T, keep: bool) {
        debug_assert!(self.len() < N, "queue is full");
        self.buf[self.tail & Self::MASK] = value;
        self.tail = self.tail.wrapping_add(usize::from(keep));
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        (!self.is_empty()).then(|| {
            let value = self.buf[self.head & Self::MASK];
            self.head = self.head.wrapping_add(1);
            value
        })
    }

    #[inline]
    pub fn pop_into<'a>(&mut self, out: &'a mut [T]) -> &'a [T] {
        let n = self.len().min(out.len());
        for slot in &mut out[..n] {
            *slot = self.buf[self.head & Self::MASK];
            self.head = self.head.wrapping_add(1);
        }
        &out[..n]
    }
}

impl<T: Copy + Default, const N: usize> Default for Queue<T, N> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
