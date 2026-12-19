//! @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
//! Explicit two-accumulator control for Duo. Let LLVM choose the
//! final schedule, including pairing loads and vectorizing the tail.
#[cfg(not(external_control))]
use super::View;
use std::arch::aarch64::*;

#[cfg(not(external_control))]
#[unsafe(export_name = "intrinsic_score")]
#[inline(never)]
pub(super) unsafe extern "C" fn score(view: View, bias: u32, out: *mut u32) -> u32 {
    // Same ordinary slice, alignment and disjoint output as other arms.
    unsafe {
        let cells = std::slice::from_raw_parts(view.ptr, view.len as usize);
        out.write(fold8(cells, bias));
    }
    0
}

#[inline(always)]
pub(super) fn fold8(cells: &[u32], bias: u32) -> u32 {
    unsafe {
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
        sum
    }
}

#[cfg(not(external_control))]
#[unsafe(export_name = "intrinsic16_score")]
#[inline(never)]
pub(super) unsafe extern "C" fn score16(view: View, bias: u32, out: *mut u32) -> u32 {
    // Four independent accumulators and four advancing index vectors.
    // Every load is contained in one complete 16-word chunk.
    unsafe {
        let cells = std::slice::from_raw_parts(view.ptr, view.len as usize);
        out.write(fold16::<false>(cells, bias));
    }
    0
}

// @ref LLP 0049.017.012.000#label-results
#[inline(always)]
pub(super) fn fold16<const EIGHT: bool>(cells: &[u32], bias: u32) -> u32 {
    unsafe {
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
        let mut base = chunks.len() * 16;
        let mut tail = tail;
        if EIGHT && let Some((mid, last)) = tail.split_first_chunk::<8>() {
            for j in 0..2 {
                let v = vld1q_u32(mid.as_ptr().add(4 * j));
                let term = vbicq_u32(veorq_u32(v, indices[j]), vceqzq_u32(v));
                sums[j] = vaddq_u32(sums[j], term);
            }
            base += 8;
            tail = last;
        }
        let lo = vaddq_u32(sums[0], sums[1]);
        let hi = vaddq_u32(sums[2], sums[3]);
        let mut sum = bias.wrapping_add(vaddvq_u32(vaddq_u32(lo, hi)));
        for (j, &v) in tail.iter().enumerate() {
            if v != 0 {
                sum = sum.wrapping_add(v ^ (base + j) as u32);
            }
        }
        sum
    }
}

// Unrestricted comparison only. Two inclusive scans in registers
// change the ordered trace. Carry the last lane of each into the next tile.
#[inline(always)]
pub(super) fn fused4(cells: &mut [u32]) -> (u32, u32) {
    unsafe {
        let zero = vdupq_n_u32(0);
        let scan = |x| {
            let a = vaddq_u32(x, vextq_u32::<3>(zero, x));
            vaddq_u32(a, vextq_u32::<2>(zero, a))
        };
        let (tiles, tail) = cells.as_chunks_mut::<4>();
        let (mut velocity, mut position, mut scores) = (zero, zero, zero);
        let mut index = vld1q_u32([0, 1, 2, 3].as_ptr());
        let base = tiles.len() * 4;
        for tile in tiles {
            let speeds = vaddq_u32(velocity, scan(vld1q_u32(tile.as_ptr())));
            velocity = vdupq_laneq_u32::<3>(speeds);
            let values = vaddq_u32(position, scan(speeds));
            position = vdupq_laneq_u32::<3>(values);
            vst1q_u32(tile.as_mut_ptr(), values);
            scores = vaddq_u32(
                scores,
                vbicq_u32(veorq_u32(values, index), vceqzq_u32(values)),
            );
            index = vaddq_u32(index, vdupq_n_u32(4));
        }
        let mut v = vgetq_lane_u32::<0>(velocity);
        let mut p = vgetq_lane_u32::<0>(position);
        let mut sum = vaddvq_u32(scores);
        for (j, x) in tail.iter_mut().enumerate() {
            v = v.wrapping_add(*x);
            p = p.wrapping_add(v);
            *x = p;
            if p != 0 {
                sum = sum.wrapping_add(p ^ (base + j) as u32);
            }
        }
        (p, p.wrapping_add(sum))
    }
}
