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
