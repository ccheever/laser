// Wrap each public entry from outside its body so an early return cannot
// skip the check. Each thread must complete an analysis ABI call.
std::thread_local! {
    static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    #[cfg(pa_probe)]
    static PROBED: std::cell::RefCell<std::collections::BTreeSet<&'static str>>
        = const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}
fn measure<T>(f: impl FnOnce() -> T) -> Option<T> {
    let before = CALLS.get();
    let value = f();
    (CALLS.get() != before).then_some(value)
}
fn audited<T>(entry: &'static str, body: impl FnOnce() -> T) -> T {
    let value = measure(body).unwrap_or_else(|| panic!("K bypass in {entry}"));
    // Inject an early return of the exact correct answer. The same guard
    // must reject this invocation even though output comparison cannot.
    #[cfg(pa_probe)]
    if PROBED.with_borrow_mut(|probed| probed.insert(entry)) {
        assert!(measure(|| &value).is_none());
        eprintln!("REJECTED_BYPASS {entry}");
    }
    value
}
