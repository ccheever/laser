thread_local! {
    static SKIP:std::cell::Cell<u32>=const{std::cell::Cell::new(99)};
}

fn skip(op: u32) -> bool {
    SKIP.get() == op
}

/// Audit controls for the isolated differential binary.
pub fn steps_skip(op: u32) {
    SKIP.set(op)
}
/// Calls since the preceding sample.
pub fn steps_hits() -> [usize; 9] {
    steps_ffi::completed_calls()
}

/// Check impossible input lengths without allocating the corresponding rows.
pub fn steps_count_limits() {
    let max = u32::MAX as usize;
    assert_eq!(super::grow(max / 2), Some(max - 1));
    assert_eq!(super::grow(max / 2 + 1), Some(max));
    assert_eq!(super::grow(max), None);
    assert_eq!(super::byte_capacity(max / 2 + 1), max);
    assert_eq!(super::byte_capacity(max), max);
    let last = u32::MAX as usize / 11;
    assert_eq!(super::word_count(last), Some(last * 11));
    assert_eq!(super::word_count(last + 1), None);
    assert_eq!(super::word_count(usize::MAX), None);
}
