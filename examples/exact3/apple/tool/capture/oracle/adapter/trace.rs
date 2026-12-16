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
