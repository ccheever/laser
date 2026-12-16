use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
static WATCH: AtomicUsize = AtomicUsize::new(0);
static HITS: AtomicUsize = AtomicUsize::new(0);
static CHANGE: AtomicBool = AtomicBool::new(false);
static ARMED: AtomicBool = AtomicBool::new(false);
pub fn watch(target: usize, change: bool) {
    ARMED.store(false, SeqCst);
    WATCH.store(target, SeqCst);
    CHANGE.store(change, SeqCst);
    HITS.store(0, SeqCst);
}
pub fn arm() {
    ARMED.store(true, SeqCst);
}
pub fn disarm() -> usize {
    ARMED.store(false, SeqCst);
    HITS.load(SeqCst)
}
fn selected(target: usize) -> bool {
    ARMED.load(SeqCst) && WATCH.load(SeqCst) == target
}
#[no_mangle]
pub extern "C" fn fx_observed(target: usize) {
    if selected(target) {
        HITS.fetch_add(1, SeqCst);
    }
}
fn perturb(target: usize) -> bool {
    selected(target) && CHANGE.load(SeqCst)
}
