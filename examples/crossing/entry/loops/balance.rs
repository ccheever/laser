// Independent direct Rust caller. Use the same optimized leaves as the ABI control.
fn independent<const UNROLL: bool>(rows: &mut [&mut [u32]], seed: u32, mode: u32) -> u32 {
    let first = if mode == 0 {
        control::brighten(rows[1], seed)
    } else {
        control::scan::<UNROLL>(rows[0], seed)
    };
    let total = control::scan::<UNROLL>(rows[1], first);
    if total == 0 {
        return total;
    }
    control::brighten(rows[0], total)
}
