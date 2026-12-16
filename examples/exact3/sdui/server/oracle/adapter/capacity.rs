// Never jump past the last buffer representable by a K slice.
pub fn extent(n: usize) -> usize {
    n.min(u32::MAX as usize)
}
pub fn grow(n: usize) -> usize {
    let next = extent(n.saturating_mul(2));
    assert!(next > n, "output exhausted the K slice");
    next
}
