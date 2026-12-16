// Test-only evidence. Write at most one observation per test thread
// after a successful call into the generated ABI.
pub(crate) fn observe_call() {
    thread_local! {
        static FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }
    if !FIRST.with(|v| v.replace(false)) {
        return;
    }
    let Some(path) = std::env::var_os("RESOURCE_TRACE") else {
        return;
    };
    let thread = std::thread::current();
    let Some(name) = thread.name() else {
        return;
    };
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(format!("{name}\n").as_bytes()).unwrap();
}
