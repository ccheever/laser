pub(crate) fn next_capacity(size: usize) -> usize {
    // Reserve the two highest reply lengths for refusal codes.
    let limit = usize::try_from(u32::MAX - 2).unwrap();
    assert!(size < limit, "background result exceeds ABI length");
    size.saturating_mul(2).min(limit)
}

pub(crate) fn words(value: u64) -> (usize, usize) {
    let low = value & u64::from(u32::MAX);
    (
        usize::try_from(value >> 32).unwrap(),
        usize::try_from(low).unwrap(),
    )
}

pub(crate) fn append_size(current: usize, add: usize) -> u32 {
    let end = current
        .checked_add(add)
        .expect("background length overflow");
    u32::try_from(end).expect("background input exceeds ABI length")
}

// Seed the three loans from this call. A continuation can expand further,
// so the regular bounded retry still applies.
pub(crate) fn initial_capacity(state: usize, command: usize, completion: usize) -> usize {
    state
        .saturating_add(command)
        .saturating_add(completion)
        .saturating_add(256)
        .min(usize::try_from(u32::MAX - 2).unwrap())
}
