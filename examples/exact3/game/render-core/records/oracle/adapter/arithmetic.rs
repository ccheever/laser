// Rust 1.100.1 cannot query cfg(overflow_checks) on stable. Translate
// K's two overflow outcomes using the actual compilation mode.
fn clip_overflow(code: u32) -> bool {
    let _ = u32::MAX + (code & 1);
    let _ = 0u32 - (code >> 1);
    code != 0
}
