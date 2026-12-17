//! @ref LLP 0049.012.005#revision — compile separately with the
//! same CPU and optimization level as the other Rust controls.
#![no_std]

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn matched_empty(xs: &[u64; 4]) -> u64 {
    u64::from((xs[0] | xs[1] | xs[2] | xs[3]) == 0)
}
