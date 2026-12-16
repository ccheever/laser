// Test-only instrumentation in the generated binding. Count completed K
// answers, including diagnostics, but never a buffer resize or malformed call.
std::thread_local! {
    static CALLS: std::cell::Cell<[u64; 7]> = const { std::cell::Cell::new([0; 7]) };
}
pub fn calls(op: u32) -> u64 {
    CALLS.get()[op as usize]
}
fn record_call(op: u32) {
    let i = op as usize;
    let mut counts = CALLS.get();
    counts[i] += 1;
    CALLS.set(counts);
    static FIRST: [std::sync::Once; 7] = [const { std::sync::Once::new() }; 7];
    FIRST[i].call_once(|| {
        if let Some(dir) = std::env::var_os("CLI_MODULE_TRACE") {
            std::fs::write(std::path::PathBuf::from(dir).join(op.to_string()), b"returned").unwrap();
        }
    });
}

// A normal call count cannot distinguish consuming a result from
// discarding it. Challenge just one extra call after the comparison.
// First check the actual K bytes, then change one byte in the returned
// loan. A caller recomputing the original answer will still see "word".
std::thread_local! {
    static MARK_WRITTEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn returned_text(bytes: &mut [u8], rows: &[u32], reply: &[u32]) {
    if MARK_WRITTEN.replace(false) {
        let row = &rows[reply[1] as usize * 4..][..4];
        let start = row[2] as usize;
        assert_eq!(&bytes[start..start + row[3] as usize], b"word");
        bytes[start] = b'!';
    }
}
pub fn check_written(run: impl FnOnce() -> String) {
    MARK_WRITTEN.set(true);
    let observed = run();
    assert!(!MARK_WRITTEN.get(), "no K call for op 3");
    assert_eq!(observed, "!ord", "discarded K answer for op 3");
}
