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

// For infallible object projections. Public byte and text decoders
// apply their much smaller protocol limits before borrowing input.
pub fn width(len: usize) -> u32 {
    let result = ffi::gr_length(len as u64).unwrap();
    assert_eq!(result.code, 0, "replay count exceeds u32");
    result.written
}

// The harness sets this only in a separate negative-control process.
fn skip_entry(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if SKIP
        .get_or_init(|| std::env::var("GR_SKIP_ENTRY").ok())
        .as_deref()
        == Some(name)
    {
        eprintln!("skipped K entry {name}");
        return true;
    }
    false
}

// Count successful calls in the dynamic scope of a single text helper.
// A different caller in the same thread cannot satisfy that probe.
thread_local! {
    static TEXT_CALLS: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0; 2]) };
}
fn text_call(index: usize) {
    TEXT_CALLS.with(|c| {
        let mut counts = c.get();
        counts[index] += 1;
        c.set(counts);
    });
}
pub fn text_calls() -> [usize; 2] {
    TEXT_CALLS.with(|c| c.get())
}

fn force_text(entry: &str) -> bool {
    static FORCED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    FORCED.get_or_init(|| std::env::var("GR_FORCE_TEXT").ok()).as_deref() == Some(entry)
}
