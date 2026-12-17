//! @ref LLP 0049.012.005#one-call-per-vector — two independent
//! Rust NEON schedules for the same complete rows.
use super::Row;
use std::arch::aarch64::*;

#[inline(always)]
pub fn horizontal(rows: &[Row]) -> u64 {
    rows.iter()
        .map(|r| {
            // Two loads entirely within the borrowed four-word row. Any
            // nonzero bit makes the maximum of the four u32 lanes nonzero.
            unsafe {
                let lo = vld1q_u64(r.as_ptr());
                let hi = vld1q_u64(r.as_ptr().add(2));
                u64::from(vmaxvq_u32(vreinterpretq_u32_u64(vorrq_u64(lo, hi))) == 0)
            }
        })
        .sum()
}

#[inline(always)]
pub fn across(rows: &[Row]) -> u64 {
    let (pairs, tail) = rows.as_chunks::<2>();
    // Each load reads two consecutive rows within one pair. Each
    // matching lane contributes minus one, so subtract the mask.
    unsafe {
        let mut tally = vdupq_n_u64(0);
        for pair in pairs {
            let words = vld4q_u64(pair.as_ptr().cast());
            let lo = vorrq_u64(words.0, words.1);
            let hi = vorrq_u64(words.2, words.3);
            tally = vsubq_u64(tally, vceqzq_u64(vorrq_u64(lo, hi)));
        }
        vaddvq_u64(tally) + horizontal(tail)
    }
}
