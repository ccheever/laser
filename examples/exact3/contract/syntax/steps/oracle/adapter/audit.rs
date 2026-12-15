thread_local! {
    static SKIP:std::cell::Cell<u32>=const{std::cell::Cell::new(99)};
    static HITS:std::cell::Cell<[usize;9]>=const{std::cell::Cell::new([0;9])};
}
fn skip(op: u32) -> bool {
    if SKIP.get() == op {
        return true;
    }
    let mut hits = HITS.get();
    hits[op as usize] += 1;
    HITS.set(hits);
    false
}
/// Audit controls for the isolated differential binary.
pub fn steps_skip(op: u32) {
    SKIP.set(op)
}
/// Calls since the preceding sample.
pub fn steps_hits() -> [usize; 9] {
    HITS.replace([0; 9])
}

/// Check impossible input lengths without allocating the corresponding rows.
pub fn steps_count_limits() {
    let last = u32::MAX as usize / 11;
    assert_eq!(super::word_count(last), Some(last * 11));
    assert_eq!(super::word_count(last + 1), None);
    assert_eq!(super::word_count(usize::MAX), None);
}
