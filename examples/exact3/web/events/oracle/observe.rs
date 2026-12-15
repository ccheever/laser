// Optional per-test call census. Do not change arguments, status or output.
fn record_event_call(name: &'static str) {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::io::Write;
    use std::sync::OnceLock;
    static DIR: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    let Some(dir) = DIR.get_or_init(|| std::env::var_os("EVENT_CALLS")) else {
        return;
    };
    thread_local! {
        static SEEN: RefCell<BTreeSet<&'static str>> = RefCell::new(BTreeSet::new());
    }
    if SEEN.with(|set| set.borrow_mut().insert(name)) {
        let file = std::path::Path::new(dir).join(std::process::id().to_string());
        let mut stream = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(file)
            .unwrap();
        let line = format!("{}\t{name}\n", std::thread::current().name().unwrap_or("?"));
        stream.write_all(line.as_bytes()).unwrap();
    }
}
