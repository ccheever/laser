// One record per completed function per named test thread. This is
// appended to the generated binding, outside the production source.
fn completed(name: &'static str, id: u32) {
    use std::io::Write;
    thread_local! { static SEEN:std::cell::Cell<u128>=const {std::cell::Cell::new(0)}; }
    SEEN.with(|set| {
        let bit = 1u128 << id;
        if set.get() & bit != 0 {
            return;
        }
        set.set(set.get() | bit);
        if let Some(path) = std::env::var_os("CT_TRACE") {
            let t = std::thread::current();
            let Some(case) = t.name() else {
                return;
            };
            let bin = std::env::current_exe().unwrap();
            let bin = bin.file_name().unwrap().to_string_lossy();
            let product = bin.split('-').next().unwrap();
            let record = format!("{product}\t{case}\t{name}\n");
            let mut f = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
                .unwrap();
            f.write_all(record.as_bytes()).unwrap();
        }
    });
}

// Fault controls use the same compiled test executable. Return before
// invoking the named K export. A skipped call must never be recorded.
fn skip(name: &'static str) -> bool {
    thread_local! { static SKIP: Option<String> = std::env::var("CT_DROP_K").ok(); }
    SKIP.with(|target| {
        if target.as_deref() != Some(name) { return false; }
        eprintln!("CT_DROP_K={name}");
        true
    })
}
