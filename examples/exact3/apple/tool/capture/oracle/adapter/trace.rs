// Included solely in the independent bypass build. Attribute completed
// ABI calls to the innermost active entry, including nested emitters.
use std::cell::Cell;
thread_local! {
    static CURRENT: Cell<u32> = const { Cell::new(0) };
    static SEEN: Cell<u32> = const { Cell::new(0) };
}
pub struct Guard(u32);
impl Drop for Guard {
    fn drop(&mut self) {
        CURRENT.set(self.0)
    }
}
pub fn enter(i:u32) -> Guard {
    Guard(CURRENT.replace(1<<i))
}
pub fn observe() {
    SEEN.set(SEEN.get()|CURRENT.get());
}
pub fn seen()->u32 {SEEN.get()}

// The second control completes the ABI call and corrupts its answer.
// A wrapper ignoring that answer must fail the control.
pub fn poison() -> bool {
    thread_local! {
        static MASK: u32 = std::env::var("CAP_POISON").ok()
            .and_then(|s| s.parse().ok()).unwrap_or(0);
    }
    MASK.with(|mask| CURRENT.get() & mask != 0)
}
