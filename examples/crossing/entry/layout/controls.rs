#![crate_type = "lib"]
#![no_std]

use core::arch::aarch64::*;

#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

macro_rules! export {
    ($name:ident, $kernel:path) => {
        /// # Safety
        /// The views describe disjoint, exclusive arrays of initialized u32.
        /// A zero-length view may have a null pointer.
        /// The result is a separate, valid writable u32.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(a: View, b: View, origin: u32, out: *mut u32) -> u32 {
            let mut result = origin;
            if a.len != 0 && a.len <= b.len {
                let n = a.len as usize;
                // Only borrow the prefix we will process.
                unsafe {
                    let a = core::slice::from_raw_parts_mut(a.ptr, n);
                    let b = core::slice::from_raw_parts_mut(b.ptr, n);
                    result = $kernel(a, b, result);
                }
            }
            unsafe { out.write(result) };
            0
        }
    };
}

export!(safe_flowline, safe);
export!(tuned_flowline, tuned);
export!(vector_flowline, neon::<true>);
export!(other_flowline, neon::<false>);

#[inline(always)]
fn safe(a: &mut [u32], b: &mut [u32], mut pos: u32) -> u32 {
    for (width, change) in a.iter_mut().zip(b) {
        *width = width.wrapping_add(*change);
        pos = pos.wrapping_add(*width);
        *change = pos;
    }
    pos
}

// For adjusted widths w and inclusive coordinates c, use c[i] = c[i-8]
// + sum(w[i-7..=i]). Before the start, w is zero and c is the origin.
// Form the eight-wide sliding sums by doubling the window three times.
// Each four-wide group alternates between the two halves of the carry.
#[inline(always)]
fn tuned(a: &mut [u32], b: &mut [u32], pos: u32) -> u32 {
    const GROUP: usize = 4;
    let (x, ax) = a.as_chunks_mut::<{ 4 * GROUP }>();
    let (y, by) = b.as_chunks_mut::<{ 4 * GROUP }>();
    let mut prev = [0u32; 4];
    let mut pair = [0u32; 4];
    let mut four = [0u32; 4];
    let mut carry = [[pos; 4]; 2];
    for (x, y) in x.iter_mut().zip(y) {
        let mut v = [0u32; 4 * GROUP];
        for j in 0..4 * GROUP {
            v[j] = x[j].wrapping_add(y[j]);
        }
        *x = v;
        for k in 0..GROUP {
            let i = k * 4;
            let w = [v[i], v[i + 1], v[i + 2], v[i + 3]];
            let mut p = [prev[3], w[0], w[1], w[2]];
            for j in 0..4 {
                p[j] = p[j].wrapping_add(w[j]);
            }
            let mut q = [pair[2], pair[3], p[0], p[1]];
            for j in 0..4 {
                q[j] = q[j].wrapping_add(p[j]);
                carry[k % 2][j] = carry[k % 2][j].wrapping_add(q[j].wrapping_add(four[j]));
                y[i + j] = carry[k % 2][j];
            }
            prev = w;
            pair = p;
            four = q;
        }
    }
    safe(ax, by, carry[1][3])
}

// The inclusive prefix of one four-lane vector, starting at zero.
#[inline(always)]
unsafe fn scan(x: uint32x4_t) -> uint32x4_t {
    unsafe {
        let zero = vdupq_n_u32(0);
        let pairs = vaddq_u32(x, vextq_u32::<3>(zero, x));
        vaddq_u32(pairs, vextq_u32::<2>(zero, pairs))
    }
}

#[inline(always)]
unsafe fn tail(x: *mut u32, y: *mut u32, n: usize, mut i: usize, mut carry: uint32x4_t) -> u32 {
    unsafe {
        while i < n / 4 * 4 {
            let p = x.add(i);
            let q = y.add(i);
            let w = vaddq_u32(vld1q_u32(p), vld1q_u32(q));
            vst1q_u32(p, w);
            let local = scan(w);
            let coords = vaddq_u32(carry, local);
            vst1q_u32(q, coords);
            carry = vaddq_u32(carry, vdupq_laneq_u32::<3>(local));
            i += 4;
        }
        let mut pos = vgetq_lane_u32::<0>(carry);
        for j in n / 4 * 4..n {
            let w = x.add(j).read().wrapping_add(y.add(j).read());
            pos = pos.wrapping_add(w);
            x.add(j).write(w);
            y.add(j).write(pos);
        }
        pos
    }
}

// A final vector ending at n can overlap a full vector. Save its input
// before writing anything. Its first 4 - n%4 lanes are already included
// in the loop carry. Subtract that prefix to rebase all four outputs,
// including the overlapping lanes. This avoids a variable scalar tail.
#[inline(always)]
unsafe fn small(a: &mut [u32], b: &mut [u32], pos: u32) -> u32 {
    unsafe {
        let n = a.len();
        if n < 4 {
            return safe(a, b, pos);
        }
        let x = a.as_mut_ptr();
        let y = b.as_mut_ptr();
        let mut carry = vdupq_n_u32(pos);
        let last = vaddq_u32(vld1q_u32(x.add(n - 4)), vld1q_u32(y.add(n - 4)));
        let local = scan(last);
        // Broadcast the selected u32 by indexing its four little-endian
        // bytes inside the register. Every byte index is in 0..16.
        let index = 0x0302_0100 + (3 - n as u32 % 4) * 0x0404_0404;
        let tab = vqtbl1q_u8(
            vreinterpretq_u8_u32(local),
            vreinterpretq_u8_u32(vdupq_n_u32(index)),
        );
        let delta = vsubq_u32(local, vreinterpretq_u32_u8(tab));
        for j in 0..n / 4 {
            let w = vaddq_u32(vld1q_u32(x.add(j * 4)), vld1q_u32(y.add(j * 4)));
            vst1q_u32(x.add(j * 4), w);
            let l = scan(w);
            vst1q_u32(y.add(j * 4), vaddq_u32(carry, l));
            carry = vaddq_u32(carry, vdupq_laneq_u32::<3>(l));
        }
        let coords = vaddq_u32(carry, delta);
        vst1q_u32(x.add(n - 4), last);
        vst1q_u32(y.add(n - 4), coords);
        vgetq_lane_u32::<3>(coords)
    }
}

// Both NEON variants have the same guard, alignment and edge handling.
// The adapter supplies disjoint, initialized, equally long slices.
// All offsets are usize on a 64-bit target, with n <= u32::MAX.
#[inline(always)]
unsafe fn neon<const ROLLING: bool>(a: &mut [u32], b: &mut [u32], mut pos: u32) -> u32 {
    const VECTORS: usize = 8;
    const BLOCK: usize = 4 * VECTORS;
    let n = a.len();
    if n < 64 {
        return unsafe { small(a, b, pos) };
    }
    let x = a.as_mut_ptr();
    let y = b.as_mut_ptr();

    // Align one stream for long runs. At most three elements are peeled.
    // Each remaining vector access still supports u32-aligned storage.
    unsafe {
        let mut skip = 0;
        if n >= 1024 {
            skip = (0usize.wrapping_sub(x.addr()) & 15) >> 2;
            for i in 0..skip {
                let w = x.add(i).read().wrapping_add(y.add(i).read());
                x.add(i).write(w);
                pos = pos.wrapping_add(w);
                y.add(i).write(pos);
            }
        }
        let x = x.add(skip);
        let y = y.add(skip);
        let n = n - skip;
        let mut i = 0;
        let zero = vdupq_n_u32(0);
        let mut prev = zero;
        let mut pair = zero;
        let mut four = zero;
        let mut even = vdupq_n_u32(pos);
        let mut odd = even;
        while i < n / BLOCK * BLOCK {
            let mut v = [zero; VECTORS];
            for j in 0..VECTORS {
                v[j] = vaddq_u32(vld1q_u32(x.add(i + 4 * j)), vld1q_u32(y.add(i + 4 * j)));
            }
            for j in 0..VECTORS {
                vst1q_u32(x.add(i + 4 * j), v[j]);
            }
            if ROLLING {
                // The same sliding windows as tuned(), with cross-vector
                // extracts for the one- and two-lane shifts.
                for j in 0..VECTORS {
                    let p = vaddq_u32(vextq_u32::<3>(prev, v[j]), v[j]);
                    let s = vaddq_u32(vextq_u32::<2>(pair, p), p);
                    let delta = vaddq_u32(s, four);
                    prev = v[j];
                    pair = p;
                    four = s;
                    v[j] = if j % 2 == 0 {
                        even = vaddq_u32(even, delta);
                        even
                    } else {
                        odd = vaddq_u32(odd, delta);
                        odd
                    };
                }
            } else {
                // Independent local scans. Join two four-lane scans into
                // an eight-lane prefix, then add one shared incoming base.
                for k in 0..VECTORS / 2 {
                    let j = 2 * k;
                    let lo = scan(v[j]);
                    let hi = vaddq_u32(scan(v[j + 1]), vdupq_laneq_u32::<3>(lo));
                    v[j] = vaddq_u32(odd, lo);
                    v[j + 1] = vaddq_u32(odd, hi);
                    odd = vaddq_u32(odd, vdupq_laneq_u32::<3>(hi));
                }
            }
            for j in 0..VECTORS {
                vst1q_u32(y.add(i + 4 * j), v[j]);
            }
            i += BLOCK;
        }
        tail(x, y, n, i, vdupq_laneq_u32::<3>(odd))
    }
}
