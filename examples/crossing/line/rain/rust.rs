#![no_std]
// A committed word is the exact inclusive end of that glyph. Every prefix
// is itself an index. Cumulative widths fit in u32. Accept a whole block
// only after a u64 test of its final width (at most 25 u32 terms).
// Rejected blocks are retried in groups of four, then one word at a time.
// In particular an already excessive width rejects even a zero advance.

use core::slice;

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

#[inline(always)]
fn result(used: usize, width: u64) -> u64 {
    ((used as u64) << 32) | width
}

#[inline(always)]
fn scalar(input: &[u32], space: &mut [u32], mut used: usize, mut width: u64, limit: u64) -> u64 {
    for (&a, dest) in input.iter().zip(space) {
        let next = width + a as u64;
        if next > limit {
            break;
        }
        *dest = next as u32;
        width = next;
        used += 1;
    }
    result(used, width)
}

#[inline(always)]
// The same overlapping-window rule as search, with two four-word
// windows for lengths four through seven.
fn short(data: &[u32], x: u32) -> u32 {
    if let (Some(a), Some(b)) = (data.first_chunk::<4>(), data.last_chunk::<4>()) {
        let end = b[0] <= x;
        let chunk = core::hint::select_unpredictable(end, b, a);
        let offset = if end { data.len() - 4 } else { 0 };
        return offset as u32 + chunk.iter().map(|&v| (v <= x) as u32).sum::<u32>();
    }
    data.partition_point(|&end| end <= x) as u32
}

#[inline(always)]
// For n > 24, keep ceil(n/2) words covering the answer. The result is
// a count from 0 through n, so the right edge of a window is inclusive
// for answers. The two possible windows can overlap. The first end of
// the right window decides which one can contain the answer.
fn search(mut data: &[u32], x: u32) -> u32 {
    if data.len() < 8 {
        return short(data, x);
    }
    let first = data.as_ptr().addr();
    while data.len() > 24 {
        let half = data.len() / 2;
        let Some((_, right)) = data.split_at_checked(half) else {
            return 0;
        };
        let Some(&end) = right.first() else { return 0 };
        let Some((left, _)) = data.split_at_checked(right.len()) else {
            return 0;
        };
        data = core::hint::select_unpredictable(end <= x, right, left);
    }
    // In 8..=24 words, three windows of eight suffice. Adjacent starts
    // differ by at most eight. Choose the rightmost window whose first
    // word qualifies (or the first window if none do).
    if let (Some(a), Some(c)) = (data.first_chunk::<8>(), data.last_chunk::<8>()) {
        let mid = (data.len() - 8) / 2;
        let Some(b) = data.get(mid..).and_then(|s| s.first_chunk::<8>()) else {
            return 0;
        };
        let chunk = core::hint::select_unpredictable(b[0] <= x, b, a);
        let chunk = core::hint::select_unpredictable(c[0] <= x, c, chunk);
        // Both addresses are in the original slice, in increasing order.
        let start = (chunk.as_ptr().addr() - first) / size_of::<u32>();
        return start as u32 + chunk.iter().map(|&v| (v <= x) as u32).sum::<u32>();
    }
    0
}

#[inline(always)]
fn tail(
    mut input: &[u32],
    mut space: &mut [u32],
    mut used: usize,
    mut width: u64,
    limit: u64,
) -> u64 {
    while let Some((a, rest)) = input.split_first_chunk::<4>() {
        let Some(d) = space.first_chunk_mut::<4>() else {
            break;
        };
        let one = width + a[0] as u64;
        let two = one + a[1] as u64;
        let three = two + a[2] as u64;
        let four = two + (a[2] as u64 + a[3] as u64);
        if four > limit {
            break;
        }
        *d = [one as u32, two as u32, three as u32, four as u32];
        width = four;
        input = rest;
        space = space.get_mut(4..).unwrap_or_default();
        used += 4;
    }
    scalar(input, space, used, width, limit)
}

#[inline(always)]
// Pair sums are independent of the incoming width. Reuse the even
// partials both in the acceptance test and when emitting the block.
fn rain(
    mut input: &[u32],
    mut space: &mut [u32],
    mut used: usize,
    mut width: u64,
    limit: u64,
) -> u64 {
    while let Some((a, rest)) = input.split_first_chunk::<16>() {
        let Some(d) = space.first_chunk_mut::<16>() else {
            return result(used, width);
        };
        let a0 = a[0] as u64;
        let s2 = a0 + a[1] as u64;
        let a2 = a[2] as u64;
        let s4 = s2 + (a2 + a[3] as u64);
        let a4 = a[4] as u64;
        let s6 = s4 + (a4 + a[5] as u64);
        let a6 = a[6] as u64;
        let s8 = s6 + (a6 + a[7] as u64);
        let a8 = a[8] as u64;
        let s10 = s8 + (a8 + a[9] as u64);
        let a10 = a[10] as u64;
        let s12 = s10 + (a10 + a[11] as u64);
        let a12 = a[12] as u64;
        let s14 = s12 + (a12 + a[13] as u64);
        let a14 = a[14] as u64;
        let s16 = s14 + (a14 + a[15] as u64);
        let next = width + s16;
        if next > limit {
            break;
        }
        d[0] = (width + a0) as u32;
        d[1] = (width + s2) as u32;
        d[2] = (width + s2 + a2) as u32;
        d[3] = (width + s4) as u32;
        d[4] = (width + s4 + a4) as u32;
        d[5] = (width + s6) as u32;
        d[6] = (width + s6 + a6) as u32;
        d[7] = (width + s8) as u32;
        d[8] = (width + s8 + a8) as u32;
        d[9] = (width + s10) as u32;
        d[10] = (width + s10 + a10) as u32;
        d[11] = (width + s12) as u32;
        d[12] = (width + s12 + a12) as u32;
        d[13] = (width + s14) as u32;
        d[14] = (width + s14 + a14) as u32;
        d[15] = (width + s16) as u32;
        width = next;
        used += 16;
        input = rest;
        space = space.get_mut(16..).unwrap_or_default();
    }
    tail(input, space, used, width, limit)
}
#[inline(always)]
// Mix sixteen NEON lanes with eight scalar words. The vector reduction
// and scalar sums can run independently until the acceptance test.
fn gale(
    mut input: &[u32],
    mut space: &mut [u32],
    mut used: usize,
    mut width: u64,
    limit: u64,
) -> u64 {
    use core::arch::aarch64::*;
    #[inline(always)]
    // SAFETY: Darwin arm64 provides NEON. Shift one then two lanes,
    // filling with zeros. Called only on a block whose total fits.
    unsafe fn prefix(a: uint32x4_t) -> uint32x4_t {
        unsafe {
            let z = vdupq_n_u32(0);
            let b = vaddq_u32(a, vextq_u32::<3>(z, a));
            vaddq_u32(b, vextq_u32::<2>(z, b))
        }
    }
    while let Some((a, rest)) = input.split_first_chunk::<24>() {
        let Some(d) = space.first_chunk_mut::<24>() else {
            return result(used, width);
        };
        // SAFETY: a and d each contain 24 words. Every NEON load and
        // store covers four words at offset 0, 4, 8 or 12. No vector
        // alignment is required. The store sequence follows validation.
        unsafe {
            let p = a.as_ptr();
            let b0 = vld1q_u32(p.add(0));
            let b1 = vld1q_u32(p.add(4));
            let b2 = vld1q_u32(p.add(8));
            let b3 = vld1q_u32(p.add(12));
            let sum = vpaddlq_u32(b0);
            let sum = vpadalq_u32(sum, b1);
            let sum = vpadalq_u32(sum, b2);
            let sum = vpadalq_u32(sum, b3);
            let offset = width + vaddvq_u64(sum);
            let a16 = a[16] as u64;
            let s18 = a16 + a[17] as u64;
            let a18 = a[18] as u64;
            let s20 = s18 + (a18 + a[19] as u64);
            let a20 = a[20] as u64;
            let s22 = s20 + (a20 + a[21] as u64);
            let a22 = a[22] as u64;
            let s24 = s22 + (a22 + a[23] as u64);
            let next = offset + s24;
            if next > limit {
                break;
            }
            let out = d.as_mut_ptr();
            let d0 = vaddq_u32(vdupq_n_u32(width as u32), prefix(b0));
            vst1q_u32(out.add(0), d0);
            let d1 = vaddq_u32(vdupq_laneq_u32::<3>(d0), prefix(b1));
            vst1q_u32(out.add(4), d1);
            let d2 = vaddq_u32(vdupq_laneq_u32::<3>(d1), prefix(b2));
            vst1q_u32(out.add(8), d2);
            let d3 = vaddq_u32(vdupq_laneq_u32::<3>(d2), prefix(b3));
            vst1q_u32(out.add(12), d3);
            d[16] = (offset + a16) as u32;
            d[17] = (offset + s18) as u32;
            d[18] = (offset + s18 + a18) as u32;
            d[19] = (offset + s20) as u32;
            d[20] = (offset + s20 + a20) as u32;
            d[21] = (offset + s22) as u32;
            d[22] = (offset + s22 + a22) as u32;
            d[23] = (offset + s24) as u32;
            width = next;
        }
        used += 24;
        input = rest;
        space = space.get_mut(24..).unwrap_or_default();
    }
    tail(input, space, used, width, limit)
}
#[inline(always)]
fn tuned_search(data: &[u32], x: u32) -> u32 {
    use core::arch::aarch64::*;
    let mut n = data.len();
    if n < 8 {
        return short(data, x);
    }
    // SAFETY: maintain base + n <= data.len(). Each probe is inside
    // the current interval. Each step retains ceil(n/2) words, taking
    // two steps only for n > 48. This leaves 8..=24 live words and
    // each terminal start is between base and base+n-8. Thus both
    // four-word NEON loads stay inside data.
    unsafe {
        let mut base = 0;
        while n > 48 {
            let half = n / 2;
            if *data.get_unchecked(base + half) <= x {
                base += half;
            }
            n -= half;
            let half = n / 2;
            if *data.get_unchecked(base + half) <= x {
                base += half;
            }
            n -= half;
        }
        if n > 24 {
            let half = n / 2;
            if *data.get_unchecked(base + half) <= x {
                base += half;
            }
            n -= half;
        }
        let last = base + n - 8;
        let mid = base + (n - 8) / 2;
        let a = *data.get_unchecked(mid) <= x;
        let b = *data.get_unchecked(last) <= x;
        base = core::hint::select_unpredictable(
            b,
            last,
            core::hint::select_unpredictable(a, mid, base),
        );
        let p = data.as_ptr().add(base);
        let target = vdupq_n_u32(x);
        // A true comparison is -1 in a signed lane.
        let a = vreinterpretq_s32_u32(vcleq_u32(vld1q_u32(p), target));
        let b = vreinterpretq_s32_u32(vcleq_u32(vld1q_u32(p.add(4)), target));
        (base as i32 - vaddvq_s32(vaddq_s32(a, b))) as u32
    }
}
// ABI contract: initialized, aligned, disjoint buffers and a writable, aligned out.
// Empty buffers may be null. On arm64 every u32 length fits isize even in bytes.
macro_rules! entry {
    ($fit:ident, $hit:ident, $append:ident, $lookup:ident) => {
        /// # Safety
        /// Each nonempty buffer must be initialized, aligned and valid
        /// for its declared length. The line must be exclusively writable,
        /// and out must be writable and aligned. All ranges are disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fit(
            a: Read,
            line: Edit,
            used: u32,
            limit: u32,
            out: *mut u64,
        ) -> u32 {
            let value = if line.len > 1 << 20 {
                u64::MAX
            } else {
                let words = if line.len == 0 {
                    &mut []
                } else {
                    unsafe { slice::from_raw_parts_mut(line.ptr, line.len as usize) }
                };
                if let Some((prefix, room)) = words.split_at_mut_checked(used as usize) {
                    let width = prefix.last().copied().unwrap_or(0);
                    let count = room.len().min(a.len as usize);
                    if count == 0 {
                        result(used as usize, width as u64)
                    } else {
                        let input = unsafe { slice::from_raw_parts(a.ptr, count) };
                        let space = room.get_mut(..count).unwrap_or_default();
                        $append(input, space, used as usize, width as u64, limit as u64)
                    }
                } else {
                    u64::MAX
                }
            };
            unsafe { *out = value };
            0
        }
        /// # Safety
        /// The nonempty line must be initialized, aligned and readable.
        /// out must be aligned, writable and disjoint from the line.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $hit(line: Read, used: u32, x: u32, out: *mut u32) -> u32 {
            let value = if used > line.len || line.len > 1 << 20 {
                u32::MAX
            } else {
                let data = if used == 0 {
                    &[]
                } else {
                    unsafe { slice::from_raw_parts(line.ptr, used as usize) }
                };
                $lookup(data, x)
            };
            unsafe { *out = value };
            0
        }
    };
}

entry!(rain_fit, rain_hit, rain, search);
entry!(gale_fit, gale_hit, gale, tuned_search);
