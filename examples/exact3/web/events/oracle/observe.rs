// Optional per-test call census. Do not change arguments, status or output.
fn record_event_call(name: &'static str) {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::io::Write;
    use std::sync::OnceLock;
    EXPECTED_CALLS.with(|state| {
        if let Some(calls) = state.borrow_mut().as_mut() {
            calls.insert(name);
        }
    });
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

// This scope is opened by the independent test, outside the adapted code.
// Calls on other threads and calls from an earlier entry cannot satisfy it.
thread_local! {
    static EXPECTED_CALLS: std::cell::RefCell<Option<std::collections::BTreeSet<&'static str>>>
        = const { std::cell::RefCell::new(None) };
}

pub fn require_calls<T>(entry: &str, expected: &[&str], invoke: impl FnOnce() -> T) -> T {
    EXPECTED_CALLS.with(|state| assert!(state.replace(Some(Default::default())).is_none()));
    ALTER.with(|a| a.set(std::env::var("EVENT_ANSWER").as_deref() == Ok(entry)));
    let value = invoke();
    ALTER.with(|a| a.set(false));
    let calls = EXPECTED_CALLS.with(|state| state.take().unwrap());
    for name in expected {
        assert!(calls.contains(name), "missing K call {entry} {name}");
    }
    for name in calls {
        println!("KCALL {entry} {name}");
    }
    value
}

// The direct test arms this only while invoking the named adapter entry.
// Neither changing the expected Rust output nor poisoning an earlier
// call can satisfy the negative control.
thread_local! {
    static ALTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn alter_answer(name: &str) -> bool {
    let enabled = ALTER.with(|a| a.get());
    if enabled {
        eprintln!("altering K answer {name}");
    }
    enabled
}
