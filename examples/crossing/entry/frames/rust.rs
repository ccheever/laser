//! @ref LLP 0049.017.013.008#experiment-before-raising-limits
#![crate_type = "lib"]
use std::arch::aarch64::*;

#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

#[inline(always)]
fn scalar<const SELECT: bool>(x: &mut [u32], y: &mut [u32], mut total: u32) -> u32 {
    for (old, live) in x.iter_mut().zip(y) {
        let d = live.wrapping_sub(*old);
        if !SELECT || d != 0 {
            *old = *live;
        }
        *live = d;
        total = total.wrapping_add(u32::from(d != 0));
    }
    total
}

// Compare the original words independently of computing the delta.
// Each true equality contributes -1, hence the final correction by n.
/// # Safety
/// The two disjoint slices must have equal lengths. LANES is 1, 2 or 4.
#[inline(always)]
unsafe fn vectors<const LANES: usize>(x: &mut [u32], y: &mut [u32], s: u32) -> u32 {
    let batch = LANES * 4;
    let n = x.len() / batch * batch;
    // Both slices have the same extent and are exclusively borrowed.
    // The rounded endpoint excludes every incomplete vector.
    let count = unsafe {
        let zero = vdupq_n_u32(0);
        let mut counts = [zero; LANES];
        for i in (0..n).step_by(batch) {
            for (j, sum) in counts.iter_mut().enumerate() {
                let left = x.as_mut_ptr().add(i + 4 * j);
                let right = y.as_mut_ptr().add(i + 4 * j);
                let old = vld1q_u32(left);
                let live = vld1q_u32(right);
                let d = vsubq_u32(live, old);
                let term = vceqq_u32(live, old);
                vst1q_u32(left, live);
                vst1q_u32(right, d);
                *sum = vaddq_u32(*sum, term);
            }
        }
        let value = counts.into_iter().fold(zero, |a, b| vaddq_u32(a, b));
        s.wrapping_add(vaddvq_u32(value)).wrapping_add(n as u32)
    };
    scalar::<false>(&mut x[n..], &mut y[n..], count)
}

// Same 16, 8, 4, 1 partition and pairwise reduction as the K author.
// LLVM remains free to pick instructions, schedule and registers.
/// # Safety
/// The two disjoint slices must have equal lengths.
#[inline(always)]
unsafe fn matched(x: &mut [u32], y: &mut [u32], s: u32) -> u32 {
    let mut i = 0;
    let n = x.len();
    // A block only runs when both equal-length views have room.
    unsafe {
        let mut acc = vdupq_n_u32(0);
        let mut chunk = |p| {
            let left = x.as_mut_ptr().add(p);
            let right = y.as_mut_ptr().add(p);
            let live = vld1q_u32(right);
            let diff = vsubq_u32(live, vld1q_u32(left));
            vst1q_u32(left, live);
            vst1q_u32(right, diff);
            vbicq_u32(vdupq_n_u32(1), vceqzq_u32(diff))
        };
        while n - i >= 16 {
            acc = vaddq_u32(acc, vaddq_u32(chunk(i), chunk(i + 4)));
            acc = vaddq_u32(acc, vaddq_u32(chunk(i + 8), chunk(i + 12)));
            i += 16;
        }
        if n - i >= 8 {
            acc = vaddq_u32(acc, vaddq_u32(chunk(i), chunk(i + 4)));
            i += 8;
        }
        if n - i >= 4 {
            acc = vaddq_u32(acc, chunk(i));
        }
        // All preceding widths divide the stream into full quads.
        let end = n - n % 4;
        scalar::<false>(
            &mut x[end..],
            &mut y[end..],
            s.wrapping_add(vaddvq_u32(acc)),
        )
    }
}

// The identical raw ABI requires initialized, stable, disjoint views,
// exclusive edits, representable endpoints and a separate live output.
// The Rust adapter also needs non-null aligned pointers for empty
// slices. The caller passes pointers obtained from valid Rust slices.
macro_rules! adapter {
    ($name:ident,$worker:expr) => {
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(a: View, b: View, s: u32, out: *mut u32) -> u32 {
            let n = a.len as usize;
            unsafe {
                out.write(if a.len > b.len {
                    s
                } else {
                    $worker(
                        std::slice::from_raw_parts_mut(a.ptr, n),
                        std::slice::from_raw_parts_mut(b.ptr, n),
                        s,
                    )
                });
            }
            0
        }
    };
}
adapter!(iterator_delta, scalar::<false>);
adapter!(selective_delta, scalar::<true>);
adapter!(four_delta, vectors::<1>);
adapter!(eight_delta, vectors::<2>);
adapter!(sixteen_delta, vectors::<4>);
adapter!(matched_delta, matched);

#[cfg(return_trial)]
include!("../returns/undo.rs");

#[cfg(window_trial)]
include!("../windows/overlap.rs");

#[cfg(interval_trial)]
include!("../intervals/matched.rs");
