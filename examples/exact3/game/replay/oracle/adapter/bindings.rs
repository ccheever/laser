include!("abi/gr.rs");

// Written at most once per entry point and libtest thread, after a
// successful K return. This observes calls without altering test sources.
fn record_entry(name: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("GR_REPLAY_TRACE") {
        let thread = std::thread::current();
        let row = format!("{}\t{}\n", thread.name().unwrap_or("unnamed"), name);
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(row.as_bytes())
            .unwrap();
    }
}
