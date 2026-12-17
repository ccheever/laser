//! @ref LLP 0049.012.009#revision — external Rust with four partials
//! and the same six Arm64 instructions on each four-word row.
#![no_std]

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

#[inline(always)]
fn row(words: &[u64; 4]) -> u64 {
    let n: u64;
    // Each complete immutable row supplies both 16-byte loads.
    unsafe {
        core::arch::asm!(
          "ldp q0, q1, [x0]",
          "cnt v0.16b, v0.16b", "cnt v1.16b, v1.16b",
          "add v0.16b, v0.16b, v1.16b",
          "uaddlv h0, v0.16b", "umov w1, v0.h[0]",
          in("x0") words.as_ptr(), out("x1") n,
          out("v0") _, out("v1") _, options(readonly,nostack,preserves_flags));
    }
    n
}

/// # Safety
/// Called through the same Rust slice adapter as K. The input
/// pointer is nonnull, initialized and live for len shared words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn same_value_batch(s: Slice) -> Pair {
    if s.len % 4 != 0 {
        return Pair {
            status: 4,
            value: 0,
        };
    }
    let xs = unsafe { core::slice::from_raw_parts(s.ptr, s.len as usize) };
    let (groups, rest) = xs.as_chunks::<4>().0.as_chunks::<4>();
    let mut counters = [0; 4];
    for group in groups {
        for i in 0..4 {
            counters[i] += row(&group[i]);
        }
    }
    Pair {
        status: 0,
        value: counters.iter().sum::<u64>() + rest.iter().map(row).sum::<u64>(),
    }
}
