//! @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
//! Explicit two-accumulator control for Duo. Let LLVM choose the
//! final schedule, including pairing loads and vectorizing the tail.
use super::View;
use std::arch::aarch64::*;

#[unsafe(export_name = "intrinsic_score")]
#[inline(never)]
pub(super) unsafe extern "C" fn score(view: View, bias: u32, out: *mut u32) -> u32 {
    // Same ordinary slice, alignment and disjoint output as other arms.
    unsafe {
        let cells = std::slice::from_raw_parts(view.ptr, view.len as usize);
        let (chunks, tail) = cells.as_chunks::<8>();
        let mut a = vdupq_n_u32(0);
        let mut b = a;
        let mut i = vld1q_u32([0, 1, 2, 3].as_ptr());
        for chunk in chunks {
            let x = vld1q_u32(chunk.as_ptr());
            let y = vld1q_u32(chunk.as_ptr().add(4));
            let j = vaddq_u32(i, vdupq_n_u32(4));
            a = vaddq_u32(a, vbicq_u32(veorq_u32(x, i), vceqzq_u32(x)));
            b = vaddq_u32(b, vbicq_u32(veorq_u32(y, j), vceqzq_u32(y)));
            i = vaddq_u32(i, vdupq_n_u32(8));
        }
        let mut sum = bias.wrapping_add(vaddvq_u32(vaddq_u32(a, b)));
        for (j, &v) in tail.iter().enumerate() {
            if v != 0 {
                sum = sum.wrapping_add(v ^ (chunks.len() * 8 + j) as u32);
            }
        }
        out.write(sum);
    }
    0
}

#[unsafe(export_name = "intrinsic16_score")]
#[inline(never)]
pub(super) unsafe extern "C" fn score16(view: View, bias: u32, out: *mut u32) -> u32 {
    // Four independent accumulators and four advancing index vectors.
    // Every load is contained in one complete 16-word chunk.
    unsafe {
        let cells = std::slice::from_raw_parts(view.ptr, view.len as usize);
        let (chunks, tail) = cells.as_chunks::<16>();
        let mut sums = [vdupq_n_u32(0); 4];
        let mut indices = [
            vld1q_u32([0, 1, 2, 3].as_ptr()),
            vld1q_u32([4, 5, 6, 7].as_ptr()),
            vld1q_u32([8, 9, 10, 11].as_ptr()),
            vld1q_u32([12, 13, 14, 15].as_ptr()),
        ];
        for chunk in chunks {
            for j in 0..4 {
                let v = vld1q_u32(chunk.as_ptr().add(4 * j));
                let term = vbicq_u32(veorq_u32(v, indices[j]), vceqzq_u32(v));
                sums[j] = vaddq_u32(sums[j], term);
                indices[j] = vaddq_u32(indices[j], vdupq_n_u32(16));
            }
        }
        let lo = vaddq_u32(sums[0], sums[1]);
        let hi = vaddq_u32(sums[2], sums[3]);
        let mut sum = bias.wrapping_add(vaddvq_u32(vaddq_u32(lo, hi)));
        for (j, &v) in tail.iter().enumerate() {
            if v != 0 {
                sum = sum.wrapping_add(v ^ (chunks.len() * 16 + j) as u32);
            }
        }
        out.write(sum);
    }
    0
}
