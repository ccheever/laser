// Disabled during the unmodified suites. Only the probe and render
// driver enable tracking at mask zero. Skip runs record no calls.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
// Only the single-threaded control driver changes the watch mask.
struct Bits(AtomicU64, AtomicU64);
impl Bits {
    const fn empty() -> Self {
        Self(AtomicU64::new(0), AtomicU64::new(0))
    }
    fn load(&self, order: std::sync::atomic::Ordering) -> u128 {
        u128::from(self.0.load(order)) | (u128::from(self.1.load(order)) << 64)
    }
    fn store(&self, bits: u128, order: std::sync::atomic::Ordering) {
        self.0.store(bits as u64, order);
        self.1.store((bits >> 64) as u64, order);
    }
    fn fetch_or(&self, bits: u128, order: std::sync::atomic::Ordering) {
        self.0.fetch_or(bits as u64, order);
        self.1.fetch_or((bits >> 64) as u64, order);
    }
}
static WATCH: Bits = Bits::empty();
static SEEN: Bits = Bits::empty();
pub fn start(mask: u128) {
    WATCH.store(mask | (1 << 127), Relaxed);
}
// Low bits select a whole entry. Higher bits select one source location.
pub fn bypass(bits: u128) -> bool {
    let mask = WATCH.load(Relaxed);
    mask & (1 << 126) == 0 && mask & bits != 0
}
pub fn replace_result(bits: u128) -> bool {
    let mask = WATCH.load(Relaxed);
    mask & (1 << 126) != 0 && mask & bits != 0
}
static SITES: Bits = Bits::empty();
pub fn recording() -> bool {
    WATCH.load(Relaxed) == 1 << 127
}
pub fn observed(index: u32, bit: u128) {
    if bit != 0 {
        SEEN.fetch_or(1 << index, Relaxed);
        SITES.fetch_or(bit, Relaxed);
    }
}
pub fn observed_calls() -> u128 {
    SEEN.load(Relaxed)
}
pub fn observed_sites() -> u128 {
    SITES.load(Relaxed)
}
