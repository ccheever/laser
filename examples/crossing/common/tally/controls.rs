// Checked counters, Darwin arm64. Rust 2024, optimized with target-cpu=native.
use core::arch::aarch64::*;
use core::slice::from_raw_parts_mut;

// Safety of the raw operations relies on the exclusive one-allocation
// input and disjoint result described on ordinary. Zero-length packets
// are allowed to have a null base.
#[repr(C)]
pub struct Packet {
    pub ptr: *mut u32,
    pub len: u32,
}

impl Packet {
    #[inline(always)]
    unsafe fn words(&mut self) -> &mut [u32] {
        if self.len == 0 {
            &mut []
        } else {
            unsafe { from_raw_parts_mut(self.ptr, self.len as usize) }
        }
    }
}

const BAD_CUT: u64 = 1 << 32;
const BAD_KEY: u64 = 2 << 32;

#[inline(always)]
fn scalar(words: &mut [u32], cut: usize) -> u64 {
    let Some((keys, bins)) = words.split_at_mut_checked(cut) else {
        return BAD_CUT;
    };
    for (i, &key) in keys.iter().enumerate() {
        if key as usize >= bins.len() {
            return BAD_KEY | i as u64;
        }
    }
    for &key in keys.iter() {
        let Some(slot) = bins.get_mut(key as usize) else {
            // Unreachable following successful validation.
            return BAD_KEY;
        };
        *slot = slot.wrapping_add(1);
    }
    0
}

/// # Safety
/// Packet is exclusive initialized storage for len words (possibly null
/// for zero length). Out is a separate aligned writable result slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ordinary(mut packet: Packet, cut: u32, out: *mut u64) -> u32 {
    unsafe {
        out.write(scalar(packet.words(), cut as usize));
    }
    0
}

#[inline(always)]
unsafe fn extremes16(p: *const u32) -> (uint32x4_t, uint32x4_t) {
    unsafe {
        let a = vld1q_u32(p);
        let b = vld1q_u32(p.add(4));
        let c = vld1q_u32(p.add(8));
        let d = vld1q_u32(p.add(12));
        let top = vmaxq_u32(vmaxq_u32(a, b), vmaxq_u32(c, d));
        let bot = vminq_u32(vminq_u32(a, b), vminq_u32(c, d));
        (bot, top)
    }
}

// One nibble per flag, in address order on Darwin arm64.
#[inline(always)]
unsafe fn mask16(p: *const u32, bound: u32) -> u64 {
    unsafe {
        let test = |ptr| vmovn_u32(vcgeq_u32(vld1q_u32(ptr), vdupq_n_u32(bound)));
        let a = vmovn_u16(vcombine_u16(test(p), test(p.add(4))));
        let b = vmovn_u16(vcombine_u16(test(p.add(8)), test(p.add(12))));
        let bits = vshrn_n_u16::<4>(vreinterpretq_u16_u8(vcombine_u8(a, b)));
        vget_lane_u64::<0>(vreinterpret_u64_u8(bits))
    }
}

// Success returns enclosing (lo,hi). Failure returns (index,MAX).
// No key equal to MAX is valid, even if the length spans all u32.
#[inline(always)]
unsafe fn validate(keys: &[u32], bound: u32) -> (u32, u32) {
    unsafe {
        let n = keys.len();
        let p = keys.as_ptr();
        if n != 0 && *p >= bound {
            return (0, u32::MAX);
        }
        let mut i = 0;
        if n >= 16 {
            let mut lo = vdupq_n_u32(u32::MAX);
            let mut hi = vdupq_n_u32(0);
            while i + 32 <= n {
                let (a, b) = extremes16(p.add(i));
                let (c, d) = extremes16(p.add(i + 16));
                let top = vmaxq_u32(b, d);
                if vmaxvq_u32(top) >= bound {
                    break;
                }
                lo = vminq_u32(lo, vminq_u32(a, c));
                hi = vmaxq_u32(hi, top);
                i += 32;
            }
            if i == n {
                return (vminvq_u32(lo), vmaxvq_u32(hi));
            }
            // A partial block can overlap the validated prefix. Min and
            // max tolerate duplicates, so both loads stay within keys.
            if i + 32 > n {
                if n - i > 16 {
                    let (a, b) = extremes16(p.add(i));
                    lo = vminq_u32(lo, a);
                    hi = vmaxq_u32(hi, b);
                }
                let (a, b) = extremes16(p.add(n - 16));
                lo = vminq_u32(lo, a);
                hi = vmaxq_u32(hi, b);
                let peak = vmaxvq_u32(hi);
                if peak < bound {
                    return (vminvq_u32(lo), peak);
                }
            }
            // Exactly one failed block is under consideration, at most
            // 32 keys. If the first window passes, the second must fail.
            let j = i.min(n - 16);
            let failed = mask16(p.add(j), bound);
            if failed != 0 {
                return (j as u32 + failed.trailing_zeros() / 4, u32::MAX);
            }
            let j = (j + 16).min(n - 16);
            let failed = mask16(p.add(j), bound);
            return (j as u32 + failed.trailing_zeros() / 4, u32::MAX);
        } else if n >= 4 {
            // Cover 4 through 15 words by up to four overlapping loads.
            let a = vld1q_u32(p);
            let b = vld1q_u32(p.add(n - 4));
            let j = (n - 4).min(4);
            let c = vld1q_u32(p.add(j));
            let d = vld1q_u32(p.add(n - 4 - j));
            let peak = vmaxvq_u32(vmaxq_u32(vmaxq_u32(a, b), vmaxq_u32(c, d)));
            if peak < bound {
                return (
                    vminvq_u32(vminq_u32(vminq_u32(a, b), vminq_u32(c, d))),
                    peak,
                );
            }
        }
        for (i, &key) in keys.iter().enumerate() {
            if key >= bound {
                return (i as u32, u32::MAX);
            }
        }
        // Tiny inputs take the scatter path.
        (0, u32::MAX - 1)
    }
}

#[inline(always)]
unsafe fn scatter(keys: &[u32], bins: &mut [u32]) {
    // Validation established key < bins.len() and the split keeps
    // subsequent increments from changing any key. Preserve order within
    // an unrolled group, including repeated destinations.
    unsafe {
        let mut incr = |key: u32| {
            let p = bins.as_mut_ptr().add(key as usize);
            p.write(p.read().wrapping_add(1));
        };
        let (chunks, rest) = keys.as_chunks::<8>();
        for &[a, b, c, d, e, f, g, h] in chunks {
            incr(a);
            incr(b);
            incr(c);
            incr(d);
            incr(e);
            incr(f);
            incr(g);
            incr(h);
        }
        for &k in rest {
            incr(k);
        }
    }
}

#[inline(always)]
unsafe fn update(keys: &[u32], bins: &mut [u32], lo: u32, hi: u32) {
    unsafe {
        if hi == lo {
            let p = bins.as_mut_ptr().add(lo as usize);
            p.write(p.read().wrapping_add(keys.len() as u32));
            return;
        }
        if keys.len() >= 16 {
            match hi - lo {
                1..=3 => return count_packed::<2>(keys, bins, lo, hi),
                4..=7 => return count_packed::<4>(keys, bins, lo, hi),
                8..=15 => return count_packed::<8>(keys, bins, lo, hi),
                _ => {}
            }
        }
        scatter(keys, bins);
    }
}

// Table i packs two counters per byte. A hit on i adds one in the low
// nibble, a hit on i+width adds one in the high nibble.
const fn tables(width: usize) -> [[u8; 16]; 8] {
    let mut tabs = [[0; 16]; 8];
    let mut i = 0;
    while i < width {
        tabs[i][i] = 1;
        tabs[i][i + width] = 16;
        i += 1;
    }
    tabs
}

// Called only for 2, 4 or 8 tables, hi - lo < 2*P and hi < bins.len().
// Each of 16 independent lanes sees at most 15 keys before widening.
// No carry can cross a nibble. Each total is at most the u32 input length.
#[inline(always)]
unsafe fn count_packed<const P: usize>(keys: &[u32], bins: &mut [u32], lo: u32, hi: u32) {
    unsafe {
        let maps = const { tables(P) };
        let first = vdupq_n_u8(lo as u8);
        let mut totals = [0u32; 16];
        let (chunks, rest) = keys.as_chunks::<16>();
        for batch in chunks.chunks(15) {
            let mut sums = [vdupq_n_u8(0); P];
            for chunk in batch {
                let p = chunk.as_ptr();
                let a = vreinterpretq_u16_u32(vld1q_u32(p));
                let b = vreinterpretq_u16_u32(vld1q_u32(p.add(4)));
                let c = vreinterpretq_u16_u32(vld1q_u32(p.add(8)));
                let d = vreinterpretq_u16_u32(vld1q_u32(p.add(12)));
                // Keep the low byte of each u32. Since validated keys lie
                // in [lo,lo+15], byte subtraction modulo 256 yields the
                // exact offset even when the interval straddles 255.
                let ab = vreinterpretq_u8_u16(vuzp1q_u16(a, b));
                let cd = vreinterpretq_u8_u16(vuzp1q_u16(c, d));
                let bytes = vsubq_u8(vuzp1q_u8(ab, cd), first);
                for i in 0..P {
                    let map = vld1q_u8(maps[i].as_ptr());
                    sums[i] = vaddq_u8(sums[i], vqtbl1q_u8(map, bytes));
                }
            }
            for i in 0..P {
                totals[i] += vaddlvq_u8(vandq_u8(sums[i], vdupq_n_u8(15))) as u32;
                totals[i + P] += vaddlvq_u8(vshrq_n_u8::<4>(sums[i])) as u32;
            }
        }
        // Only the actual observed extent can be accessed. In particular
        // the last partial group need not have any bins above hi.
        for i in 0..(hi - lo) as usize + 1 {
            let p = bins.as_mut_ptr().add(lo as usize + i);
            p.write(p.read().wrapping_add(*totals.get_unchecked(i)));
        }
        for &k in rest {
            let p = bins.as_mut_ptr().add(k as usize);
            p.write(p.read().wrapping_add(1));
        }
    }
}

#[inline(never)]
unsafe fn check_call(keys: &[u32], bound: u32) -> (u32, u32) {
    unsafe { validate(keys, bound) }
}

#[inline(never)]
unsafe fn apply_call(keys: &[u32], bins: &mut [u32], lo: u32, hi: u32) {
    unsafe { update(keys, bins, lo, hi) }
}

// The split is checked before either subslice is formed. A successful
// validation covers every key and mutation cannot reach the keys.
#[inline(always)]
unsafe fn entry<const CALLS: bool>(mut packet: Packet, cut: u32, out: *mut u64) -> u32 {
    unsafe {
        let answer = if cut > packet.len {
            BAD_CUT
        } else {
            let bound = packet.len - cut;
            let (keys, bins) = packet.words().split_at_mut_unchecked(cut as usize);
            let (lo, hi) = if CALLS {
                check_call(keys, bound)
            } else {
                validate(keys, bound)
            };
            if hi == u32::MAX {
                BAD_KEY | lo as u64
            } else {
                if CALLS {
                    apply_call(keys, bins, lo, hi)
                } else {
                    update(keys, bins, lo, hi)
                }
                0
            }
        };
        out.write(answer);
    }
    0
}

/// # Safety
/// Same storage contract as ordinary.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned(packet: Packet, cut: u32, out: *mut u64) -> u32 {
    unsafe { entry::<false>(packet, cut, out) }
}

/// # Safety
/// Same storage contract as ordinary.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn required_calls(packet: Packet, cut: u32, out: *mut u64) -> u32 {
    unsafe { entry::<true>(packet, cut, out) }
}
