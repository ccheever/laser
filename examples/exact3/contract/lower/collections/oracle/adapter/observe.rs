// Test-only instrumentation in the generated Rust binding. Only a
// successful return from the actual foreign function records a hit.
fn cl_observe(name: &'static str, skipped: bool) {
    use std::{cell::RefCell, collections::HashSet, io::Write};
    thread_local! { static SEEN: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new()); }
    if !SEEN.with(|set| set.borrow_mut().insert(name)) {
        return;
    }
    if let Some(path) = std::env::var_os("CL_ABI_TRACE") {
        let entry = format!(
            "{}\t{}\t{}\t{}\n",
            std::env::current_exe().unwrap().display(),
            std::thread::current().name().unwrap_or("-"),
            name,
            u8::from(skipped)
        );
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(entry.as_bytes())
            .unwrap();
    }
}

fn cl_skip(name: &'static str) -> bool {
    static SKIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if SKIP
        .get_or_init(|| std::env::var("CL_ABI_SKIP").ok())
        .as_deref()
        == Some(name)
    {
        cl_observe(name, true);
        return true;
    }
    false
}

fn cl_replace(name: &'static str) -> bool {
    static REPLACE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if REPLACE.get_or_init(|| std::env::var("CL_ABI_REPLACE").ok()).as_deref() == Some(name) {
        cl_observe(name, true);
        return true;
    }
    false
}
