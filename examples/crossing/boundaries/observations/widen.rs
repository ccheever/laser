//! @ref LLP 0049.012.007#revision — compare the actual schedule under
//! the same checked external interfaces as well as in an inline caller.
#![no_std]
use core::arch::aarch64::*;

#[inline(always)]
pub fn empty(xs: &[u64; 4]) -> u64 {
    unsafe {
        // Both loads are entirely within the shared four-word array.
        let a = vld1q_u64(xs.as_ptr());
        let b = vld1q_u64(xs.as_ptr().add(2));
        u64::from(vaddlvq_u8(vreinterpretq_u8_u64(vorrq_u64(a, b))) == 0)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn widen_fixed_4_cleared(xs: &[u64; 4]) -> u64 {
    empty(xs)
}

#[repr(C)]
pub struct Slice {
    ptr: *const u64,
    len: u32,
}

#[repr(C)]
pub struct Pair {
    status: u64,
    value: u64,
}

/// # Safety
/// The same generated wrapper supplies a nonnull, initialized, immutable
/// slice even for zero length. Every u32 word count fits on this target.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn widen_value_tally(xs: Slice) -> Pair {
    if xs.len % 4 != 0 {
        return Pair {
            status: 4,
            value: 0,
        };
    }
    let data = unsafe { core::slice::from_raw_parts(xs.ptr, xs.len as usize) };
    let value = data.as_chunks::<4>().0.iter().map(empty).sum();
    Pair { status: 0, value }
}
