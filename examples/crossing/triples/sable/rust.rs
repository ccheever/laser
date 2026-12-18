//! Read-only, wrapping RGB patch comparison for Darwin arm64.
#![no_std]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slice {
    pub ptr: *const u32,
    pub len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pair {
    pub status: u64,
    pub value: u64,
}

const INVALID: Pair = Pair {
    status: 4,
    value: 0,
};
const fn success(value: u64) -> Pair {
    Pair { status: 0, value }
}

#[inline(always)]
fn valid(a: Slice, b: Slice) -> bool {
    a.len == b.len && a.len.is_multiple_of(3)
}

#[inline(always)]
unsafe fn dot(a: *const u32, b: *const u32, n: usize) -> u64 {
    let mut acc = 0u64;
    for i in 0..n {
        // SAFETY: i < n within both read-only ranges. They may overlap.
        unsafe {
            acc = acc.wrapping_add(u64::from(*a.add(i)) * u64::from(*b.add(i)));
        }
    }
    acc
}

#[inline(always)]
unsafe fn plain(a: Slice, b: Slice) -> Pair {
    if !valid(a, b) {
        return INVALID;
    }
    // SAFETY: both lengths match and zero words never dereference a pointer.
    success(unsafe { dot(a.ptr, b.ptr, a.len as usize) })
}

/// Sum the widened products modulo 2^64, or return (4, 0) on invalid lengths.
///
/// # Safety
/// Each nonempty input must point to len aligned, initialized, readable u32
/// words in one allocation that stay unchanged throughout this call. Empty
/// inputs may be null. The two input ranges may overlap arbitrarily.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sable_plain(a: Slice, b: Slice) -> Pair {
    unsafe { plain(a, b) }
}

/// Give the first RGB triple weight four and every other triple weight one.
///
/// # Safety
/// Same input contract as [sable_plain].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sable_score(a: Slice, b: Slice) -> Pair {
    if !valid(a, b) {
        return INVALID;
    }
    if a.len < 3 {
        return success(0);
    }
    // SAFETY: since both lengths equal 3k for k >= 1, each has a first
    // triple and a valid (possibly empty) suffix. Both calls must succeed.
    unsafe {
        let first = plain(Slice { len: 3, ..a }, Slice { len: 3, ..b });
        let len = a.len - 3;
        let tail = plain(
            Slice {
                ptr: a.ptr.add(3),
                len,
            },
            Slice {
                ptr: b.ptr.add(3),
                len,
            },
        );
        success((first.value << 2).wrapping_add(tail.value))
    }
}

use core::arch::aarch64::*;

// SAFETY: x and y each have four initialized words at offset i. All
// products are unsigned and widened. Keep the two halves independent.
#[inline(always)]
unsafe fn accumulate4(
    acc: (uint64x2_t, uint64x2_t),
    x: *const u32,
    y: *const u32,
    i: usize,
) -> (uint64x2_t, uint64x2_t) {
    unsafe {
        let a = vld1q_u32(x.add(i));
        let b = vld1q_u32(y.add(i));
        (
            vmlal_u32(acc.0, vget_low_u32(a), vget_low_u32(b)),
            vmlal_high_u32(acc.1, a, b),
        )
    }
}

/// Independently scheduled weighted sum for Darwin arm64 (NEON).
///
/// # Safety
/// Same input contract as [sable_plain].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sable_tuned(a: Slice, b: Slice) -> Pair {
    if a.len != b.len {
        return INVALID;
    }
    let n = a.len as usize;
    let (x, y) = (a.ptr, b.ptr);
    if n == 3 {
        // SAFETY: both lengths are exactly three, hence valid.
        return success(unsafe { dot(x, y, 3) } << 2);
    }
    if !a.len.is_multiple_of(3) {
        return INVALID;
    }
    if n == 0 {
        return success(0);
    }
    // SAFETY: first triple exists. All further reads require a full group
    // of the stated width in [i, n). Pointer indices fit on the 64-bit host.
    unsafe {
        let dc = dot(x, y, 3);
        // Start at the original base to preserve alignment on long blocks.
        // Include the DC bin once in this sum and add the other three copies.
        let z = vdupq_n_u64(0);
        let mut p = (z, z);
        let mut q = (z, z);
        let mut r = (z, z);
        let mut s = (z, z);
        for block in 0..n / 16 {
            let i = block * 16;
            p = accumulate4(p, x, y, i);
            q = accumulate4(q, x, y, i + 4);
            r = accumulate4(r, x, y, i + 8);
            s = accumulate4(s, x, y, i + 12);
        }
        let mut i = n & !15;
        if n & 8 != 0 {
            p = accumulate4(p, x, y, i);
            q = accumulate4(q, x, y, i + 4);
            i += 8;
        }
        if n & 4 != 0 {
            r = accumulate4(r, x, y, i);
            i += 4;
        }
        if n & 2 != 0 {
            s.0 = vmlal_u32(s.0, vld1_u32(x.add(i)), vld1_u32(y.add(i)));
            i += 2;
        }
        let mut scalar = dc.wrapping_mul(3);
        if n & 1 != 0 {
            scalar = scalar.wrapping_add(dot(x.add(i), y.add(i), 1));
        }
        let pq = vaddq_u64(vaddq_u64(p.0, p.1), vaddq_u64(q.0, q.1));
        let rs = vaddq_u64(vaddq_u64(r.0, r.1), vaddq_u64(s.0, s.1));
        success(scalar.wrapping_add(vaddvq_u64(vaddq_u64(pq, rs))))
    }
}
