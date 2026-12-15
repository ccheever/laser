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
