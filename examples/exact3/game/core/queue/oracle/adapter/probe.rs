// Debug controls in the scratch adapter only. A scope spans any helper
// calls made by the selected entry, and ends before its caller resumes.
use std::cell::Cell;
thread_local! {
    static SKIP: Option<String> = std::env::var("GC_QUEUE_SKIP").ok();
    static TWIST: Option<String> = std::env::var("GC_QUEUE_TWIST").ok();
    static ACTIVE: Cell<Option<&'static str>> = const { Cell::new(None) };
}
pub(crate) fn skip(name: &str) -> bool {
    let omit = SKIP.with(|f| f.as_deref() == Some(name));
    if omit {
        eprintln!("bypassed {name}");
    }
    omit
}
pub(crate) struct Scope(Option<&'static str>);
pub(crate) fn enter(name: &'static str) -> Scope {
    let old = ACTIVE.with(Cell::get);
    if TWIST.with(|f| f.as_deref() == Some(name)) {
        ACTIVE.with(|f| f.set(Some(name)));
    }
    Scope(old)
}
impl Drop for Scope {
    fn drop(&mut self) {
        ACTIVE.with(|f| f.set(self.0));
    }
}
fn twist(entry: &str, binding: &str) -> bool {
    let selected = ACTIVE.with(|f| f.get() == Some(entry));
    if selected {
        eprintln!("changed {entry} {binding}");
    }
    selected
}
