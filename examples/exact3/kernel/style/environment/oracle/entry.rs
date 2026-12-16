// Test-only call scope. Nested public entries have their own scope,
// even when two methods dispatch to the same exported binding.
thread_local! {
    static TARGET: String=std::env::var("KS_ENTRY").unwrap_or_default();
    static ORIGINAL: bool=std::env::var_os("KS_ORIGINAL").is_some();
    static ACTIVE:std::cell::Cell<&'static str>=const {std::cell::Cell::new("")};
}
pub struct Entry(&'static str, pub bool);
impl Drop for Entry {
    fn drop(&mut self) {
        ACTIVE.set(self.0)
    }
}
fn record_entry(event: &str) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("KS_ENTRY_LOG").unwrap())
        .unwrap();
    writeln!(f, "{event}").unwrap();
}
pub fn entry(key: &'static str, binding: &'static str) -> Entry {
    let selected = TARGET.with(|s| s == key);
    let original = selected && ORIGINAL.with(|v| *v);
    if selected {
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| record_entry(if original { "original" } else { "adapter" }));
    }
    Entry(
        ACTIVE.replace(if selected { binding } else { "" }),
        original,
    )
}
fn refuse_call(name: &str) -> bool {
    if ACTIVE.get() != name {
        return false;
    }
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| record_entry(name));
    true
}
