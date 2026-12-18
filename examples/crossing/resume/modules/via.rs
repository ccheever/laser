//! @ref LLP 0049.017.010.001#actual-provider-and-cheaper-alternative
//! Separately compiled Rust controls. The caller cannot see the constant status.
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;
mod walk;

#[unsafe(no_mangle)]
unsafe extern "C" fn trial_byte(
    src: k::LaserSlice<u8>,
    dst: k::LaserMutSlice<u32>,
    out: *mut u64,
) -> u32 {
    // SAFETY: abi supplies live disjoint slices and a private return slot.
    unsafe {
        let code = std::slice::from_raw_parts(src.ptr, src.len as usize);
        let pcs = std::slice::from_raw_parts_mut(dst.ptr, dst.len as usize);
        *out = walk::direct::<true>(code, pcs);
    }
    0
}

#[unsafe(no_mangle)]
unsafe extern "C" fn trial_limited(
    src: k::LaserSlice<u8>,
    dst: k::LaserMutSlice<u32>,
    out: *mut u64,
) -> u32 {
    // SAFETY: same contract as trial_byte.
    unsafe {
        let code = std::slice::from_raw_parts(src.ptr, src.len as usize);
        let pcs = std::slice::from_raw_parts_mut(dst.ptr, dst.len as usize);
        *out = walk::limited(code, pcs);
    }
    0
}
