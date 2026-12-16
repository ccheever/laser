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

// Differential test only. Alter the answer after the real K call. The
// adapter must transport the altered answer as well as the ordinary one.
use std::sync::atomic::AtomicBool;
static MARK: AtomicBool = AtomicBool::new(false);
pub fn marked() -> bool {
    MARK.load(Relaxed)
}
pub fn mark(value: bool) {
    MARK.store(value, Relaxed);
}
