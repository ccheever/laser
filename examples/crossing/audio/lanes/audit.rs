//! Second Rust controls for the same disjoint ABI. The iterator
//! body sees pairs of native little-endian u32s on Darwin Arm64.
use core::arch::aarch64::*;
#[repr(C)]
pub struct Slice {
    ptr: *const u64,
    len: u32,
}
#[repr(C)]
pub struct Out {
    ptr: *mut u64,
    len: u32,
}

fn lanes(xs: &[u32], ys: &mut [u32], bias: u64, mask: u64) {
    for (x, y) in xs.chunks_exact(2).zip(ys.chunks_exact_mut(2)) {
        y[0] = x[0].wrapping_add(bias as u32) ^ mask as u32;
        y[1] = x[1].wrapping_add((bias >> 32) as u32) ^ (mask >> 32) as u32;
    }
}

#[inline(always)]
unsafe fn run<const SIMD: bool>(
    src: Slice,
    dst: Out,
    bias: u64,
    mask: u64,
    result: *mut u32,
) -> u32 {
    let n = src.len;
    if n == 0 || n != dst.len || n % 2 != 0 {
        unsafe {
            result.write(0);
        }
        return 0;
    }
    let xs = unsafe { core::slice::from_raw_parts(src.ptr.cast::<u32>(), 2 * n as usize) };
    let ys = unsafe { core::slice::from_raw_parts_mut(dst.ptr.cast::<u32>(), 2 * n as usize) };
    if SIMD {
        let mut x = xs.chunks_exact(16);
        let mut y = ys.chunks_exact_mut(16);
        unsafe {
            let b = vreinterpretq_u32_u64(vdupq_n_u64(bias));
            let m = vreinterpretq_u32_u64(vdupq_n_u64(mask));
            for (s, t) in x.by_ref().zip(y.by_ref()) {
                let p = s.as_ptr();
                let q = t.as_mut_ptr();
                let a = vld1q_u32(p);
                let c = vld1q_u32(p.add(4));
                let d = vld1q_u32(p.add(8));
                let e = vld1q_u32(p.add(12));
                let f = |v| veorq_u32(vaddq_u32(v, b), m);
                vst1q_u32(q, f(a));
                vst1q_u32(q.add(4), f(c));
                vst1q_u32(q.add(8), f(d));
                vst1q_u32(q.add(12), f(e));
            }
        }
        lanes(x.remainder(), y.into_remainder(), bias, mask);
    } else {
        lanes(xs, ys, bias, mask);
    }
    unsafe {
        result.write(n);
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn safe_apply(
    src: Slice,
    dst: Out,
    bias: u64,
    mask: u64,
    result: *mut u32,
) -> u32 {
    unsafe { run::<false>(src, dst, bias, mask, result) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn simd_apply(
    src: Slice,
    dst: Out,
    bias: u64,
    mask: u64,
    result: *mut u32,
) -> u32 {
    unsafe { run::<true>(src, dst, bias, mask, result) }
}
