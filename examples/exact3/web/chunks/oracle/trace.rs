// Appended only to the differential binding. Record a completed ABI call,
// including domain errors, after the generated status check. Some operations
// retry a short buffer or render an additional error message.
use std::cell::Cell;
thread_local! {
    static LAST: Cell<Option<&'static str>> = const { Cell::new(None) };
    static FAULT: Cell<bool> = const { Cell::new(false) };
}
fn returned(name: &'static str, result: i64) -> i64 {
    if matches!(name, "web_chunks_message" | "web_chunks_closure_message") {
        return result;
    }
    LAST.set(Some(name));
    if FAULT.get() { 0 } else { result }
}
pub fn inject_fault(on: bool) {
    FAULT.set(on);
}
pub fn took(entry: &str) -> bool {
    LAST.replace(None) == Some(entry)
}
