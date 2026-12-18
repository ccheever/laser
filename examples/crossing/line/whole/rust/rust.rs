#![no_std]
// Development replay of gold/asm.S on Darwin arm64. Cumulative ends,
// including duplicates, are the entire persistent representation.
use core::arch::aarch64::*;
use core::hint::select_unpredictable;

#[repr(C)]
pub struct Read {
    ptr: *const u32,
    len: u32,
}
#[repr(C)]
pub struct Edit {
    ptr: *mut u32,
    len: u32,
}

const MAX: u32 = 1 << 20;

#[inline(always)]
fn four(width: u64, words: [u32; 4]) -> [u64; 4] {
    let [a, b, c, d] = words.map(u64::from);
    let mid = width + (a + b);
    [width + a, mid, mid + c, mid + (c + d)]
}

#[inline(always)]
fn local(words: uint32x4_t, pairs: uint64x2_t) -> uint32x4_t {
    // For [a,b,c,d], take [a,a+b,c,c+d] from alternating low words.
    // On little-endian arm64, bytes 0..3 are the low word of a+b.
    // Out-of-range indices produce zeros, giving [0,0,a+b,a+b].
    // SAFETY: NEON is baseline on Darwin arm64. The mask has 16 bytes.
    unsafe {
        let mask = [
            255, 255, 255, 255, 255, 255, 255, 255, 0, 1, 2, 3, 0, 1, 2, 3,
        ];
        let abcd = vtrn1q_u32(words, vreinterpretq_u32_u64(pairs));
        let carry = vqtbl1q_u8(vreinterpretq_u8_u64(pairs), vld1q_u8(mask.as_ptr()));
        vaddq_u32(abcd, vreinterpretq_u32_u8(carry))
    }
}

#[inline(always)]
unsafe fn fit(a: Read, line: Edit, used: u32, limit: u64) -> u64 {
    if line.len > MAX || used > line.len {
        return u64::MAX;
    }
    let mut n = a.len.min(line.len - used);
    let mut src = a.ptr;
    let mut dst = line.ptr.wrapping_add(used as usize);
    // SAFETY: The caller provides disjoint input and line storage. The
    // old word exists iff used > 0. n bounds both readable and appendable
    // words at the cursors. Each accepted group advances both equally.
    // Only word alignment is needed, including for the array and NEON
    // loads and stores. No access is made through an empty buffer.
    unsafe {
        let mut width = if used == 0 { 0 } else { *dst.sub(1) as u64 };
        while n >= 24 {
            let a0 = vld1q_u32(src);
            let a1 = vld1q_u32(src.add(4));
            let a2 = vld1q_u32(src.add(12));
            let a3 = vld1q_u32(src.add(16));
            let p0 = vpaddlq_u32(a0);
            let p1 = vpaddlq_u32(a1);
            let p2 = vpaddlq_u32(a2);
            let p3 = vpaddlq_u32(a3);
            // Reassociate the two exact eight-word totals as pairwise
            // reductions so LLVM keeps all four widening sums for local().
            let first = vaddvq_u64(vpaddq_u64(p0, p1));
            let second = vaddvq_u64(vpaddq_u64(p2, p3));
            let mid = four(width + first, *src.add(8).cast::<[u32; 4]>());
            let end = four(mid[3] + second, *src.add(20).cast::<[u32; 4]>());
            // At most 25 u32 terms. Unsigned monotonicity makes this
            // exact check sufficient for all subsequent narrow adds.
            if end[3] > limit {
                n = 24;
                break;
            }
            let d0 = vaddq_u32(local(a0, p0), vdupq_n_u32(width as u32));
            let d1 = vaddq_u32(local(a1, p1), vdupq_laneq_u32::<3>(d0));
            let d2 = vaddq_u32(local(a2, p2), vdupq_n_u32(mid[3] as u32));
            let d3 = vaddq_u32(local(a3, p3), vdupq_laneq_u32::<3>(d2));
            vst1q_u32(dst, d0);
            vst1q_u32(dst.add(4), d1);
            *dst.add(8).cast::<[u32; 4]>() = mid.map(|w| w as u32);
            vst1q_u32(dst.add(12), d2);
            vst1q_u32(dst.add(16), d3);
            *dst.add(20).cast::<[u32; 4]>() = end.map(|w| w as u32);
            width = end[3];
            src = src.add(24);
            dst = dst.add(24);
            n -= 24;
        }
        while n >= 4 {
            let end = four(width, *src.cast::<[u32; 4]>());
            if end[3] > limit {
                break;
            }
            *dst.cast::<[u32; 4]>() = end.map(|w| w as u32);
            width = end[3];
            src = src.add(4);
            dst = dst.add(4);
            n -= 4;
        }
        while n != 0 {
            let next = width + *src as u64;
            if next > limit {
                break;
            }
            *dst = next as u32;
            width = next;
            src = src.add(1);
            dst = dst.add(1);
            n -= 1;
        }
        // Four bytes per word. Equal addresses also cover a null empty line.
        (((dst.addr() - line.ptr.addr()) as u64) << 30) | width
    }
}

/// # Safety
/// Nonempty buffers must be initialized and aligned for their declared
/// word counts. The input and committed prefix must be readable. The
/// accepted suffix and aligned out must be writable. All ranges are disjoint.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustneon_fit(
    a: Read,
    line: Edit,
    used: u32,
    limit: u32,
    out: *mut u64,
) -> u32 {
    // SAFETY: The ABI contract provides these buffers and aligned out.
    unsafe { *out = fit(a, line, used, limit as u64) };
    0
}

#[inline(always)]
unsafe fn hit(line: Read, used: u32, x: u32) -> u32 {
    if line.len > MAX || used > line.len {
        return u32::MAX;
    }
    let p = line.ptr;
    // SAFETY: Only indices below used are read. NEON loads take four
    // contiguous, word-aligned elements each. For used < 4, each scalar
    // access is individually guarded, including null for zero words.
    unsafe {
        let target = vdupq_n_u32(x);
        if used < 8 {
            if used < 4 {
                let mut count = 0;
                if used > 0 {
                    count += (*p <= x) as u32;
                }
                if used > 1 {
                    count += (*p.add(1) <= x) as u32;
                }
                if used > 2 {
                    count += (*p.add(2) <= x) as u32;
                }
                return count;
            }
            let last = used - 4;
            let a = vaddvq_u32(vcleq_u32(vld1q_u32(p), target));
            let b = vaddvq_u32(vcleq_u32(vld1q_u32(p.add(last as usize)), target));
            // Each lane contributes zero or -1. A match in the last
            // window means its start can be skipped, even with overlap.
            let end = last.wrapping_sub(b);
            return select_unpredictable(end > last, end, a.wrapping_neg());
        }

        // Let P be the largest power of two <= used. Either start of
        // the P-word window is in bounds. If the first end of the right
        // window qualifies, we may skip used-P words. Otherwise the
        // answer is at most used-P < P and belongs in the left window.
        let zeros = used.leading_zeros();
        let level = 31 - zeros;
        let power = 0x8000_0000u32 >> zeros;
        let right = p.add((used - power) as usize);
        let mut base = select_unpredictable(*right <= x, right, p);

        const { assert!(MAX == 1 << 20) }
        // Encode Gold's computed entry as a match exiting nested blocks.
        // Each step halves a 2^k-word window by testing the final end of
        // its left half. Both halves remain in bounds for either result.
        'done: {
            macro_rules! search {
                ([$($entry:lifetime $level:literal),*] $label:lifetime $k:literal, $($rest:tt)*) => {
                    $label: {
                        search!([$($entry $level,)* $label $k] $($rest)*);
                    }
                    let right = base.add(1 << ($k - 1));
                    base = select_unpredictable(*right.sub(1) <= x, right, base);
                };
                ([$($entry:lifetime $k:literal),*]) => {
                    match level {
                        $($k => break $entry,)*
                        3 => break 'done,
                        // SAFETY: 8 <= used <= MAX == 2^20, so
                        // floor(log2(used)) is in 3..=20.
                        _ => core::hint::unreachable_unchecked(),
                    }
                };
            }
            search!([] 'n4 4, 'n5 5, 'n6 6, 'n7 7, 'n8 8, 'n9 9,
                'n10 10, 'n11 11, 'n12 12, 'n13 13, 'n14 14, 'n15 15,
                'n16 16, 'n17 17, 'n18 18, 'n19 19, 'n20 20,);
        }
        // Exactly eight words remain. Each true mask contributes -1.
        let a = vcgtq_u32(vld1q_u32(base), target);
        let b = vcgtq_u32(vld1q_u32(base.add(4)), target);
        let start = (base.addr() - p.addr()) / 4;
        (start as u32 + 8).wrapping_add(vaddvq_u32(vaddq_u32(a, b)))
    }
}

/// # Safety
/// Nonempty line storage must be initialized, word-aligned and readable
/// for the declared length. out must be aligned, writable and disjoint.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustneon_hit(line: Read, used: u32, x: u32, out: *mut u32) -> u32 {
    // SAFETY: The ABI contract supplies line storage and writable out.
    unsafe { *out = hit(line, used, x) };
    0
}
