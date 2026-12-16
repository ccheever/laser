// Linked only into disposable adapter builds. Perturb a single operation,
// keeping both the FFI call and the type of the answer intact.
thread_local! {
    static VISITS: std::cell::RefCell<Vec<u32>> = Default::default();
    static CHANGE: std::cell::Cell<u32> = std::cell::Cell::new(u32::MAX);
    static ENTRY: std::cell::Cell<usize> = std::cell::Cell::new(0);
}
pub fn begin(index: usize, tag: u32) {
    finish();
    ENTRY.set(index);
    CHANGE.set(tag);
}
pub fn finish() -> Vec<u32> {
    CHANGE.set(u32::MAX);
    ENTRY.set(0);
    VISITS.with(|v| v.take())
}
fn change(tag: u32) -> bool {
    CHANGE.get() == tag
}
