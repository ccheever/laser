// Linked only by the fault probes. Count completed calls at the generated ABI.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static CALLS: AtomicUsize = AtomicUsize::new(0);
pub fn hit() {
    CALLS.fetch_add(1, Relaxed);
}
pub struct Trace(usize);
impl Trace {
    pub fn start() -> Self {
        Trace(CALLS.load(Relaxed))
    }
    pub fn skipped(&self) -> bool {
        self.0 == CALLS.load(Relaxed)
    }
}
