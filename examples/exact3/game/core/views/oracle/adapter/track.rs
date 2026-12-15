// Disabled during the unmodified suites. Only the probe and render
// driver enable tracking at mask zero. Skip runs record no calls.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
static WATCH: AtomicU64 = AtomicU64::new(0);
static SEEN: AtomicU64 = AtomicU64::new(0);
pub fn start(mask: u64) {
    WATCH.store(mask | (1 << 63), Relaxed);
}
pub fn bypass(index: u32) -> bool {
    WATCH.load(Relaxed) & (1 << index) != 0
}
pub fn observed(index: u32) {
    if WATCH.load(Relaxed) == 1 << 63 {
        SEEN.fetch_or(1 << index, Relaxed);
    }
}
pub fn observed_calls() -> u64 {
    SEEN.load(Relaxed)
}
