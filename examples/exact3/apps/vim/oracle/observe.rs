// Compiled only in a disposable copy of the adapter. Attribute a completed
// FFI call to all enclosing adapter entries, including forwarding methods.
use std::cell::RefCell;
thread_local! {
    static STACK: RefCell<Vec<&'static str>> = RefCell::new(Vec::new());
    static SEEN: RefCell<std::collections::BTreeSet<(&'static str, &'static str)>> =
        RefCell::new(std::collections::BTreeSet::new());
}
pub struct Scope;
pub fn enter(method: &'static str) -> Scope {
    STACK.with(|s| s.borrow_mut().push(method));
    Scope
}
impl Drop for Scope {
    fn drop(&mut self) {
        STACK.with(|s| s.borrow_mut().pop());
    }
}
pub fn returned(function: &'static str) {
    STACK.with(|s| {
        for &method in s.borrow().iter() {
            if SEEN.with(|set| set.borrow_mut().insert((method, function))) {
                eprintln!("K_RETURN {method} {function}");
            }
        }
    });
}
