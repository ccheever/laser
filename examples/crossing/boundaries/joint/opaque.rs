//! Rust control for the actual C ABI of words.length and its pair entry.
//! Only the generated typed wrappers in apps.rs call these symbols.
#![no_std]
use core::arch::aarch64::*;

#[repr(C)]
pub struct Input {
    ptr: *const u64,
    len: u32,
}
#[repr(C)]
pub struct Pair {
    status: u64,
    value: u64,
}

// The wrapper supplies a valid immutable slice. After the guard,
// both 16-byte loads are inside it, with no 16-byte alignment needed.
#[inline(always)]
unsafe fn first_four(data: Input) -> Pair {
    if data.len < 4 {
        return Pair {
            status: 1,
            value: 0,
        };
    }
    unsafe {
        let a = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(data.ptr)));
        let b = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(data.ptr.add(2))));
        Pair {
            status: 0,
            value: u64::from(vaddlvq_u8(vaddq_u8(a, b))),
        }
    }
}

/// # Safety
/// The input describes a live slice, exactly as for the K provider.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn opaque_value_length(data: Input) -> Pair {
    unsafe { first_four(data) }
}

/// # Safety
/// Same as opaque_value_length, with writable disjoint output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn opaque_length(data: Input, out: *mut u64) -> u32 {
    let pair = unsafe { first_four(data) };
    if pair.status == 0 {
        unsafe { out.write(pair.value) };
    }
    pair.status as u32
}

/// # Safety
/// Same valid slice as opaque_value_length, with K's exact register
/// choices. Both vector temporaries and the scalar output are declared.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hand_value_length(data: Input) -> Pair {
    if data.len < 4 {
        return Pair {
            status: 1,
            value: 0,
        };
    }
    let value: u64;
    unsafe {
        core::arch::asm!(
            "ldp q0, q1, [x0]",
            "cnt v0.16b, v0.16b",
            "cnt v1.16b, v1.16b",
            "add v0.16b, v0.16b, v1.16b",
            "uaddlv h0, v0.16b",
            "umov w1, v0.h[0]",
            in("x0") data.ptr, out("x1") value, out("v0") _, out("v1") _,
            options(nostack, preserves_flags)
        );
    }
    Pair { status: 0, value }
}
