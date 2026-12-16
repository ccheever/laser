// Rust owns the ABI conversion. A wider count cannot wrap into a smaller loan.
pub fn width(n: usize) -> u32 {
    u32::try_from(n).expect("length or count exceeds the K u32 range")
}

// The next loan after K refuses for want of room: twice the last, but never
// past the largest K slice, so the last try is u32::MAX elements rather than
// a panic at 2^32 where Rust still answers. K refusing that loan is the limit.
pub fn grow(n: usize) -> u32 {
    assert!(n < u32::MAX as usize, "K refused a loan of u32::MAX elements");
    width(n.saturating_mul(2).clamp(1, u32::MAX as usize))
}

// A tagged pair of words is a wire value, not a byte count.
pub fn low(pair: u64) -> u32 {
    u32::try_from(pair & u64::from(u32::MAX)).unwrap()
}

// Vim accepts positions beyond the buffer. Every representable document
// ends before UINT32_MAX, so an out-of-range position compares after it.
pub fn position(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
