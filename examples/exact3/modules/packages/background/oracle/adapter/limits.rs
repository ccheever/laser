pub(crate) fn next_capacity(size: usize) -> usize {
    let limit = usize::try_from(u32::MAX).unwrap();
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

// An oversized aggregate changes the transport, never the public result.
pub(crate) fn packed_size(widths: impl Iterator<Item = usize>) -> Option<u32> {
    widths
        .map(|n| u32::try_from(n).ok()?.checked_add(4))
        .try_fold(0u32, |total, n| total.checked_add(n?))
}

// Return at most one window without narrowing the absolute offset.
pub(crate) fn window(bytes: &[u8], offset: usize, width: usize) -> &[u8] {
    let rest = bytes.get(offset..).unwrap_or_default();
    &rest[..rest.len().min(width)]
}

// Seed the three loans from this call. A continuation can expand further,
// so the regular bounded retry still applies.
pub(crate) fn initial_capacity(state: usize, command: usize, completion: usize) -> usize {
    state
        .saturating_add(command)
        .saturating_add(completion)
        .saturating_add(256)
        .min(usize::try_from(u32::MAX).unwrap())
}
