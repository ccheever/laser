// Stack storage for the normal borrowed view. Grow the FFI copy only
// when a caller supplies a larger pool than fits in the inline staging area.
struct Buffer<T: Copy, const N: usize> {
    inline: [T; N],
    extra: alloc::vec::Vec<T>,
    len: usize,
}
impl<T: Copy, const N: usize> Buffer<T, N> {
    fn new(empty: T) -> Self {
        Self {
            inline: [empty; N],
            extra: alloc::vec::Vec::new(),
            len: 0,
        }
    }
    fn extend(&mut self, part: &[T]) {
        if self.len + part.len() <= N {
            self.inline[self.len..self.len + part.len()].copy_from_slice(part);
        } else {
            if self.len <= N {
                self.extra.extend_from_slice(&self.inline[..self.len]);
            }
            self.extra.extend_from_slice(part);
        }
        self.len += part.len();
    }
    fn slice(&self) -> &[T] {
        if self.len <= N {
            &self.inline[..self.len]
        } else {
            &self.extra
        }
    }
}
