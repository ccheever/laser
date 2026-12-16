// This binding is used only by the generated ABI test. Drain each path
// immediately to avoid buffering millions of test-harness log messages.
thread_local! {
    static CALLS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    static COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn event(name: &'static str) {
    CALLS.with_borrow_mut(|v| v.push(name));
}
pub(crate) fn path(entry: &str, expected: &[&str], input: (bool, i32, i32, i64)) {
    CALLS.with_borrow_mut(|calls| {
        assert_eq!(calls.as_slice(), expected, "ABI trace {entry} {input:?}");
        calls.clear();
    });
    COUNT.set(COUNT.get()+1);
}
pub(crate) fn count() -> usize {
    COUNT.get()
}
