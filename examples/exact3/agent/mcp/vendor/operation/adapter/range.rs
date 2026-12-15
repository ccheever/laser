fn checked_end(offset: usize, length: usize) -> u32 {
    offset
        .checked_add(length)
        .and_then(|n| n.try_into().ok())
        .expect("operation byte pool exceeds the u32 ABI")
}
