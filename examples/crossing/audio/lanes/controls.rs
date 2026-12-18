//! Same valid, disjoint ABI buffers as K. Compare the iterator loop
//! and an explicit four-vector unroll with a scalar remainder.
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

#[inline(always)]
unsafe fn run<const SIMD: bool>(
    src: Slice,
    dst: Out,
    bias: u64,
    mask: u64,
    result: *mut u32,
) -> u32 {
    let n = src.len;
    if n != dst.len || n % 2 != 0 || n == 0 {
        unsafe {
            result.write(0);
        }
        return 0;
    }
    let xs = unsafe { core::slice::from_raw_parts(src.ptr, n as usize) };
    let ys = unsafe { core::slice::from_raw_parts_mut(dst.ptr, n as usize) };
    let mut i = 0;
    if SIMD {
        unsafe {
            let b = vreinterpretq_u32_u64(vdupq_n_u64(bias));
            let m = vdupq_n_u64(mask);
            while i + 8 <= xs.len() {
                for j in [0, 2, 4, 6] {
                    let a = vld1q_u64(xs.as_ptr().add(i + j));
                    let sum = vaddq_u32(vreinterpretq_u32_u64(a), b);
                    vst1q_u64(
                        ys.as_mut_ptr().add(i + j),
                        veorq_u64(vreinterpretq_u64_u32(sum), m),
                    );
                }
                i += 8;
            }
        }
    }
    for (&x, y) in xs.iter().zip(ys.iter_mut()).skip(i) {
        let lo = (x as u32).wrapping_add(bias as u32);
        let hi = ((x >> 32) as u32).wrapping_add((bias >> 32) as u32);
        *y = (((hi as u64) << 32) | u64::from(lo)) ^ mask;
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
