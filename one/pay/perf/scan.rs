//! Equivalent ordinary Rust scanners; no verification claim.
//! @ref LLP 0068.037.000#what-to-measure — scalar and explicit ARM64 vector references.
#[cfg(all(vector, not(all(target_arch = "aarch64", target_endian = "little"))))]
compile_error!("the vector reference requires little-endian ARM64");
#[cfg(vector)]
use std::arch::aarch64::*;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe(data: *const u8, len: u32, start: u32) -> u32 {
    if start >= len { return len; }
    // Same foreign assumption as Laser: len readable, immutable bytes.
    let text = unsafe { std::slice::from_raw_parts(data, len as usize) };
    let mut at = start as usize;
    #[cfg(vector)]
    unsafe {
        while text.len() - at >= 16 {
            let v = vld1q_u8(text.as_ptr().add(at));
            let hit = vorrq_u8(vorrq_u8(vceqq_u8(v, vdupq_n_u8(34)), vceqq_u8(v, vdupq_n_u8(92))), vcltq_u8(v, vdupq_n_u8(32)));
            let words = vreinterpretq_u64_u8(hit);
            let low = vgetq_lane_u64::<0>(words);
            let high = vgetq_lane_u64::<1>(words);
            if low != 0 { return (at + low.trailing_zeros() as usize / 8) as u32; }
            if high != 0 { return (at + 8 + high.trailing_zeros() as usize / 8) as u32; }
            at += 16;
        }
    }
    while at < text.len() {
        let byte = text[at];
        if byte == 34 || byte == 92 || byte < 32 { return at as u32; }
        at += 1;
    }
    len
}
