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
