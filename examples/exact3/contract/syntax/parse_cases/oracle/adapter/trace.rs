// Only the scratch binding has these probes. Record the first successful
// call to each export on each named test thread.
thread_local! {
    static SEEN: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = Default::default();
    static SKIP: Option<String> = std::env::var("CS_CASES_SKIP").ok();
}

fn note_call(name: &'static str) {
    if SEEN.with(|seen| seen.borrow_mut().insert(name)) {
        if let Some(path) = std::env::var_os("CS_CASES_TRACE") {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            let thread = std::thread::current();
            let test = thread.name().unwrap_or("-");
            f.write_all(format!("{test}\t{name}\n").as_bytes()).unwrap();
        }
    }
}
