// A doubled loan must still fit the u32 slice ABI. Saturate each loan
// independently so another loan can continue growing on the same retry.
pub(crate) fn grow(n: usize) -> usize {
    n.saturating_mul(2).min(u32::MAX as usize)
}

pub(crate) fn records(n: usize, header: usize) -> usize {
    grow(n - header)
        .saturating_add(header)
        .min(u32::MAX as usize)
}
