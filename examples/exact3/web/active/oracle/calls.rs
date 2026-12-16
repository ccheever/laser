// Test crate only. Observe successful returns at the generated foreign call.
// The two faults have the right answer for the chosen inputs.
thread_local! {
    static TRACE: std::cell::RefCell<Option<std::collections::BTreeMap<&'static str,u64>>> = const { std::cell::RefCell::new(None) };
    static FAULT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
pub fn trace(fault: &'static str) {
    TRACE.with(|t| *t.borrow_mut() = Some(Default::default()));
    FAULT.with(|f| f.set(fault));
}
pub fn finish() -> String {
    FAULT.with(|f| f.set(""));
    TRACE.with(|t| {
        t.borrow_mut()
            .take()
            .unwrap()
            .into_iter()
            .map(|(k, v)| format!("{k} {v}\n"))
            .collect()
    })
}
pub fn substituted(name: &str) -> bool {
    FAULT.with(|f| f.get() == name)
}
fn observed(name: &'static str) {
    TRACE.with(|t| {
        if let Some(m) = t.borrow_mut().as_mut() {
            *m.entry(name).or_default() += 1;
        }
    })
}
