//! @ref LLP 0049.011.003#revision — external with the same status and ABI.
#![no_std]
use core::arch::aarch64::*;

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
/// Called by the same checked wrapper as K, with a live, shared Rust slice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn external_value_batch(input: Slice) -> Pair {
    if input.len % 4 != 0 {
        return Pair {
            status: 4,
            value: 0,
        };
    }
    let mut total = 0;
    // Each consecutive pair of loads is inside the supplied immutable slice.
    // The maximum total is below 2^38 even at the largest accepted u32 len.
    unsafe {
        let words = core::slice::from_raw_parts(input.ptr, input.len as usize);
        for row in words.chunks_exact(4) {
            let a = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(row.as_ptr())));
            let b = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(row.as_ptr().add(2))));
            total += u64::from(vaddlvq_u8(vaddq_u8(a, b)));
        }
    }
    Pair {
        status: 0,
        value: total,
    }
}
