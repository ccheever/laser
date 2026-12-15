// Compiled only for the paired driver. Each fault skips the call itself.
thread_local! {
    static SKIP: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static HITS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
/// Suppress a single operation in the differential driver.
pub fn view_skip(op: u32) {
    SKIP.set(op);
}
/// Return and reset the runtime call mask.
pub fn view_hits() -> u64 {
    HITS.replace(0)
}
pub(super) fn skip_view(op: u32) -> bool {
    SKIP.get() == op
}
pub(super) fn hit_view(op: u32) {
    HITS.set(HITS.get() | (1 << op));
}
