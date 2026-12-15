// Rust owns the ABI conversion. A wider count cannot wrap into a smaller loan.
pub fn width(n: usize) -> u32 {
    u32::try_from(n).expect("length or count exceeds the K u32 range")
}

// A tagged pair of words is a wire value, not a byte count.
pub fn low(pair: u64) -> u32 {
    u32::try_from(pair & u64::from(u32::MAX)).unwrap()
}
