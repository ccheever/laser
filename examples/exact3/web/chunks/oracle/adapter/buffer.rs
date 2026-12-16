// The final step may be smaller than a doubling. None means a result
// would exceed the shared ABI, even with its largest possible slice.
pub(super) fn next_capacity(len: usize) -> Option<usize> {
    let next = len.saturating_mul(2).min(u32::MAX as usize);
    (next > len).then_some(next)
}
