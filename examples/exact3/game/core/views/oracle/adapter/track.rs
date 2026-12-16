// Disabled during the unmodified suites. Only the probe and render
// driver enable tracking at mask zero. Skip runs record no calls.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
static WATCH: AtomicU64 = AtomicU64::new(0);
static SEEN: AtomicU64 = AtomicU64::new(0);
pub fn start(mask: u64) {
    WATCH.store(mask | (1 << 63), Relaxed);
}
// Low bits select a whole entry. Higher bits select one source location.
pub fn bypass(bits: u64) -> bool {
    let mask = WATCH.load(Relaxed);
    mask & (1 << 62) == 0 && mask & bits != 0
}
pub fn replace_result(bits: u64) -> bool {
    let mask = WATCH.load(Relaxed);
    mask & (1 << 62) != 0 && mask & bits != 0
}
static SITES: AtomicU64 = AtomicU64::new(0);
pub fn recording() -> bool {
    WATCH.load(Relaxed) == 1 << 63
}
pub fn observed(index: u32, bit: u64) {
    if bit != 0 {
        SEEN.fetch_or(1 << index, Relaxed);
        SITES.fetch_or(bit, Relaxed);
    }
}
pub fn observed_calls() -> u64 {
    SEEN.load(Relaxed)
}
pub fn observed_sites() -> u64 {
    SITES.load(Relaxed)
}
