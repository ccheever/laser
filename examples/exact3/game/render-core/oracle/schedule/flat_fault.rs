// A separately compiled Rust control for the dynamic query. Keep the
// disabled case opaque to the caller, as for the native K entry.
#[inline(never)]
pub fn active(lo: u64, hi: u64, tag: u32, enabled: bool) -> bool {
    if !enabled || tag >= 125 {
        return false;
    }
    let word = if tag < 64 { lo } else { hi };
    word & (1u64 << (tag % 64)) != 0
}
