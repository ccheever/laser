//! @ref LLP 0049.017.013.006#evidence-before-any-speed-claim
//! Explicit NEON, eight pairs, independent sums, exact scalar tails.
#![crate_type = "lib"]
use std::arch::aarch64::*;
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

// SAFETY for each intrinsic loop. The slices are equal length. The
// rounded-down endpoint leaves two complete four-word vectors per step.
#[inline(always)]
fn lift<const FOUR: bool>(x: &mut [u32], y: &mut [u32], mut seed: u32) -> u32 {
    let end = x.len() / 8 * 8;
    unsafe {
        let mut sums = [vdupq_n_u32(0); 2];
        for i in (0..end).step_by(8) {
            for (j, s) in sums.iter_mut().enumerate() {
                let a = x.as_mut_ptr().add(i + 4 * j);
                let b = y.as_mut_ptr().add(i + 4 * j);
                let l = vld1q_u32(a);
                let r = vld1q_u32(b);
                let d = vsubq_u32(l, r);
                vst1q_u32(a, vaddq_u32(l, r));
                vst1q_u32(b, d);
                *s = vaddq_u32(*s, d);
            }
        }
        seed = seed.wrapping_sub(vaddvq_u32(vaddq_u32(sums[0], sums[1])));
        // @ref LLP 0049.017.013.007#decide-by-transfer
        if FOUR && x.len() - end >= 4 {
            let a = x.as_mut_ptr().add(end);
            let b = y.as_mut_ptr().add(end);
            let l = vld1q_u32(a);
            let r = vld1q_u32(b);
            let d = vsubq_u32(l, r);
            vst1q_u32(a, vaddq_u32(l, r));
            vst1q_u32(b, d);
            seed = seed.wrapping_sub(vaddvq_u32(d));
        }
    }
    let tail = if FOUR { x.len() / 4 * 4 } else { end };
    for (l, r) in x[tail..].iter_mut().zip(&mut y[tail..]) {
        let d = l.wrapping_sub(*r);
        *l = l.wrapping_add(*r);
        *r = d;
        seed = seed.wrapping_sub(d);
    }
    seed
}

#[inline(always)]
fn repair(x: &[u32], y: &mut [u32], mut seed: u32, mask: u32) -> u32 {
    let end = x.len() / 8 * 8;
    unsafe {
        let mut sums = [vdupq_n_u32(0); 2];
        let mask = vdupq_n_u32(mask);
        for i in (0..end).step_by(8) {
            for (j, s) in sums.iter_mut().enumerate() {
                let a = vld1q_u32(x.as_ptr().add(i + 4 * j));
                let dst = y.as_mut_ptr().add(i + 4 * j);
                let b = vld1q_u32(dst);
                let z = vceqzq_u32(a);
                let v = vaddq_u32(veorq_u32(a, mask), b);
                *s = vaddq_u32(*s, vbicq_u32(v, z));
                vst1q_u32(dst, vbslq_u32(z, b, v));
            }
        }
        seed = seed.wrapping_add(vaddvq_u32(vaddq_u32(sums[0], sums[1])));
    }
    for (&a, r) in x[end..].iter().zip(&mut y[end..]) {
        let v = (a ^ mask).wrapping_add(*r);
        *r = if a == 0 { *r } else { v };
        seed = seed.wrapping_add(if a == 0 { 0 } else { v });
    }
    seed
}

#[inline(always)]
fn ribbon(x: &mut [u32], y: &mut [u32], mut last: u32, mut slope: u32) -> u32 {
    let end = x.len() / 8 * 8;
    unsafe {
        let mut prev = vdupq_n_u32(last);
        let mut delta = vdupq_n_u32(slope);
        for i in (0..end).step_by(8) {
            for j in [i, i + 4] {
                let l = x.as_mut_ptr().add(j);
                let r = y.as_mut_ptr().add(j);
                let a = vld1q_u32(l);
                let b = vld1q_u32(r);
                let da = vsubq_u32(a, vextq_u32::<3>(prev, b));
                let db = vsubq_u32(b, a);
                vst1q_u32(l, vsubq_u32(da, vextq_u32::<3>(delta, db)));
                vst1q_u32(r, vsubq_u32(db, da));
                prev = b;
                delta = db;
            }
        }
        last = vgetq_lane_u32::<3>(prev);
        slope = vgetq_lane_u32::<3>(delta);
    }
    for (l, r) in x[end..].iter_mut().zip(&mut y[end..]) {
        let da = l.wrapping_sub(last);
        let db = r.wrapping_sub(*l);
        last = *r;
        *l = da.wrapping_sub(slope);
        *r = db.wrapping_sub(da);
        slope = db;
    }
    last
}

// All FFI adapters require stable initialized disjoint views, exclusive
// edits and separate writable output as in the chosen K applications.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_lift(a: View, b: View, s: u32, out: *mut u32) -> u32 {
    let n = a.len as usize;
    unsafe {
        out.write(if a.len > b.len {
            s
        } else {
            lift::<false>(
                std::slice::from_raw_parts_mut(a.ptr, n),
                std::slice::from_raw_parts_mut(b.ptr, n),
                s,
            )
        })
    }
    0
}
#[cfg(join_trial)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn four_lift(a: View, b: View, s: u32, out: *mut u32) -> u32 {
    let n = a.len as usize;
    unsafe {
        out.write(if a.len > b.len {
            s
        } else {
            lift::<true>(
                std::slice::from_raw_parts_mut(a.ptr, n),
                std::slice::from_raw_parts_mut(b.ptr, n),
                s,
            )
        })
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32 {
    let n = a.len as usize;
    unsafe {
        out.write(if a.len > b.len {
            s
        } else {
            repair(
                std::slice::from_raw_parts(a.ptr, n),
                std::slice::from_raw_parts_mut(b.ptr, n),
                s,
                m,
            )
        })
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32 {
    let n = a.len as usize;
    unsafe {
        out.write(if a.len > b.len {
            s
        } else {
            ribbon(
                std::slice::from_raw_parts_mut(a.ptr, n),
                std::slice::from_raw_parts_mut(b.ptr, n),
                s,
                m,
            )
        })
    }
    0
}
