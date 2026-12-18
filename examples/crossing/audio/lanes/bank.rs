//! @ref LLP 0049.016.006#trial — same disjoint buffers and tail choices.
use core::arch::aarch64::*;

#[repr(C)]
pub struct Input(*const u64, u32);

#[repr(C)]
pub struct Output(*mut u64, u32);

// Callers check that each remaining run has at least 2*N words.
#[inline(always)]
unsafe fn step<const N: usize>(src: *const u32, dst: *mut u32, b: uint32x4_t, m: uint32x4_t) {
    unsafe {
        let v: [uint32x4_t; N] =
            core::array::from_fn(|i| veorq_u32(vaddq_u32(vld1q_u32(src.add(4 * i)), b), m));
        for (i, x) in v.into_iter().enumerate() {
            vst1q_u32(dst.add(4 * i), x);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn matched_apply(
    src: Input,
    dst: Output,
    bias: u64,
    mask: u64,
    out: *mut u32,
) -> u32 {
    let n = src.1;
    if n == 0 || n != dst.1 || n % 2 != 0 {
        unsafe { out.write(0) }
        return 0;
    }
    unsafe {
        let words = n as usize;
        let xs = core::slice::from_raw_parts(src.0.cast::<u32>(), 2 * words);
        let ys = core::slice::from_raw_parts_mut(dst.0.cast::<u32>(), 2 * words);
        let b = vreinterpretq_u32_u64(vdupq_n_u64(bias));
        let m = vreinterpretq_u32_u64(vdupq_n_u64(mask));
        let mut i = 0;
        while words - i >= 16 {
            step::<8>(xs.as_ptr().add(2 * i), ys.as_mut_ptr().add(2 * i), b, m);
            i += 16;
        }
        if words - i >= 8 {
            step::<4>(xs.as_ptr().add(2 * i), ys.as_mut_ptr().add(2 * i), b, m);
            i += 8;
        }
        if words - i >= 4 {
            step::<2>(xs.as_ptr().add(2 * i), ys.as_mut_ptr().add(2 * i), b, m);
            i += 4;
        }
        if words - i >= 2 {
            step::<1>(xs.as_ptr().add(2 * i), ys.as_mut_ptr().add(2 * i), b, m);
        }
        out.write(n);
    }
    0
}
