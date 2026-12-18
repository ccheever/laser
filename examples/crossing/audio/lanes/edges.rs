//! @ref LLP 0049.016.005#revision — same disjoint buffers, eight
//! independent vectors and a vector tail. Keep the original Rust arms too.
use core::arch::aarch64::*;

#[repr(C)]
pub struct Input {
    ptr: *const u64,
    len: u32,
}

#[repr(C)]
pub struct Output {
    ptr: *mut u64,
    len: u32,
}

#[inline(always)]
unsafe fn transform(src: Input, dst: Output, bias: u64, mask: u64, out: *mut u32) -> u32 {
    let n = src.len;
    if n == 0 || n != dst.len || n % 2 != 0 {
        unsafe {
            out.write(0);
        }
        return 0;
    }
    unsafe {
        let xs = core::slice::from_raw_parts(src.ptr.cast::<u32>(), 2 * n as usize);
        let ys = core::slice::from_raw_parts_mut(dst.ptr.cast::<u32>(), 2 * n as usize);
        let mut input = xs.chunks_exact(32);
        let mut output = ys.chunks_exact_mut(32);
        let b = vreinterpretq_u32_u64(vdupq_n_u64(bias));
        let m = vreinterpretq_u32_u64(vdupq_n_u64(mask));
        let f = |v| veorq_u32(vaddq_u32(v, b), m);
        for (s, t) in input.by_ref().zip(output.by_ref()) {
            let at = |i| vld1q_u32(s.as_ptr().add(i));
            let write = |p: *mut u32, v| vst1q_u32(p, f(v));
            let a = [at(0), at(4), at(8), at(12), at(16), at(20), at(24), at(28)];
            for (i, v) in a.into_iter().enumerate() {
                write(t.as_mut_ptr().add(4 * i), v);
            }
        }
        for (s, t) in input
            .remainder()
            .chunks_exact(4)
            .zip(output.into_remainder().chunks_exact_mut(4))
        {
            vst1q_u32(t.as_mut_ptr(), f(vld1q_u32(s.as_ptr())));
        }
        out.write(n);
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vector_apply(x: Input, y: Output, b: u64, m: u64, out: *mut u32) -> u32 {
    unsafe { transform(x, y, b, m, out) }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn separate_run(x: Input, y: Output, b: u64, m: u64, out: *mut u32) -> u32 {
    unsafe { transform(x, y, b, m, out) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn split_apply(x: Input, y: Output, b: u64, m: u64, out: *mut u32) -> u32 {
    let mut count = 0;
    let code = unsafe { separate_run(x, y, b, m, &mut count) };
    if code == 0 {
        unsafe {
            out.write(count);
        }
    }
    code
}
