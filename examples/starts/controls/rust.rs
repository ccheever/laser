#![no_std]
//! Allocation-free C ABI baselines. See notes.md for caller obligations.

use core::arch::aarch64::*;

// All pointer arithmetic is bounded by validated u32 element counts. Buffers
// are host-owned; no Rust references are created across the ABI boundary.
#[inline(never)]
unsafe fn carry_impl(
    defs: *const u64, nd: u32, uses: *const u64, nu: u32,
    incoming: *mut u64, ni: u32, after: *mut u64, na: u32,
) -> u64 {
    if nd != nu || nd != ni || nd != na || nd & 3 != 0 { return 0; }
    unsafe {
        let mut lo = vdupq_n_u64(0);
        let mut hi = vdupq_n_u64(0);
        let mut i = nd as usize;
        while i != 0 {
            i -= 4;
            let a = vbicq_u64(lo, vld1q_u64(defs.add(i)));
            let b = vbicq_u64(hi, vld1q_u64(defs.add(i + 2)));
            vst1q_u64(after.add(i), a);
            vst1q_u64(after.add(i + 2), b);
            lo = vorrq_u64(a, vld1q_u64(uses.add(i)));
            hi = vorrq_u64(b, vld1q_u64(uses.add(i + 2)));
            vst1q_u64(incoming.add(i), lo);
            vst1q_u64(incoming.add(i + 2), hi);
        }
    }
    1
}

#[inline(never)]
unsafe fn unfold_impl(data: *mut u64, n: u32) -> u64 {
    if n < 2 { return 1; }
    unsafe {
        let mut prev = *data;
        let mut i = 1usize;
        let n = n as usize;
        // Four scalar steps remove most loop overhead while keeping exact
        // prefix commits on a zero input (including decoded zeros).
        while n - i >= 4 {
            let a = *data.add(i);
            if a == 0 { return 0; }
            prev ^= a;
            *data.add(i) = prev;
            let b = *data.add(i + 1);
            if b == 0 { return 0; }
            prev ^= b;
            *data.add(i + 1) = prev;
            let c = *data.add(i + 2);
            if c == 0 { return 0; }
            prev ^= c;
            *data.add(i + 2) = prev;
            let d = *data.add(i + 3);
            if d == 0 { return 0; }
            prev ^= d;
            *data.add(i + 3) = prev;
            i += 4;
        }
        while i < n {
            let word = *data.add(i);
            if word == 0 { return 0; }
            prev ^= word;
            *data.add(i) = prev;
            i += 1;
        }
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_carry(
    defs: *const u64, nd: u32, uses: *const u64, nu: u32,
    incoming: *mut u64, ni: u32, after: *mut u64, na: u32,
) -> u64 {
    unsafe { carry_impl(defs, nd, uses, nu, incoming, ni, after, na) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_unfold(data: *mut u64, n: u32) -> u64 {
    unsafe { unfold_impl(data, n) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_compose(
    src: *const u64, ns: u32, incoming: *mut u64, ni: u32,
    after: *mut u64, na: u32,
) -> u64 {
    if ns == 0 { return 2; }
    unsafe {
        if carry_impl(src, ns - 1, src.add(1), ns - 1, incoming, ni, after, na) == 0 {
            return 2;
        }
        unfold_impl(incoming, ni)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_solve(
    graph: *const u32, ng: u32, edges: *const u32, ne: u32,
    defs: *const u64, nd: u32, uses: *const u64, nu: u32,
    incoming: *mut u64, ni: u32, after: *mut u64, na: u32,
    limit: u64,
) -> u64 {
    if ng & 3 != 0 || ne & 1 != 0 || nd != ng || nu != ng || ni != ng || na != ng
        || limit == u64::MAX {
        return u64::MAX;
    }
    unsafe {
        let n = ng as usize;
        let mut endpoint = 0u32;
        let mut dirty = vdupq_n_u64(0);
        let mut i = 0usize;
        while i < n {
            let s0 = *graph.add(i);
            let s1 = *graph.add(i + 1);
            if (s0 != u32::MAX && (s0 >= ng || s0 & 3 != 0))
                || (s1 != u32::MAX && (s1 >= ng || s1 & 3 != 0)) {
                return u64::MAX;
            }
            let start = *graph.add(i + 2);
            let stop = *graph.add(i + 3);
            if start != endpoint || stop < start || stop > ne || stop & 1 != 0 {
                return u64::MAX;
            }
            endpoint = stop;
            dirty = vorrq_u64(dirty, vld1q_u64(incoming.add(i)));
            dirty = vorrq_u64(dirty, vld1q_u64(incoming.add(i + 2)));
            dirty = vorrq_u64(dirty, vld1q_u64(after.add(i)));
            dirty = vorrq_u64(dirty, vld1q_u64(after.add(i + 2)));
            i += 4;
        }
        if endpoint != ne || vmaxvq_u32(vreinterpretq_u32_u64(dirty)) != 0 {
            return u64::MAX;
        }
        let mut e = 0usize;
        while e < ne as usize {
            let target = *edges.add(e);
            if target >= ng || target & 3 != 0 { return u64::MAX; }
            e += 2;
        }
        if limit == 0 { return 0; }
        if n == 0 { return 1; }

        let lanes_lo = vld1q_u64([0u64, 1].as_ptr());
        let lanes_hi = vld1q_u64([2u64, 3].as_ptr());
        let mut pass = 0u64;
        while pass < limit {
            pass += 1;
            let mut changed = vdupq_n_u64(0);
            let mut row = n;
            while row != 0 {
                row -= 4;
                let s0 = *graph.add(row);
                let s1 = *graph.add(row + 1);
                let mut lo = vdupq_n_u64(0);
                let mut hi = vdupq_n_u64(0);
                if s0 != u32::MAX {
                    lo = vld1q_u64(incoming.add(s0 as usize));
                    hi = vld1q_u64(incoming.add(s0 as usize + 2));
                }
                if s1 != u32::MAX {
                    lo = vorrq_u64(lo, vld1q_u64(incoming.add(s1 as usize)));
                    hi = vorrq_u64(hi, vld1q_u64(incoming.add(s1 as usize + 2)));
                }
                lo = vbicq_u64(lo, vld1q_u64(defs.add(row)));
                hi = vbicq_u64(hi, vld1q_u64(defs.add(row + 2)));
                let mut edge = *graph.add(row + 2) as usize;
                let stop = *graph.add(row + 3) as usize;
                while edge < stop {
                    let target = *edges.add(edge) as usize;
                    let reg = *edges.add(edge + 1);
                    let bit = vdupq_n_u64(1u64 << (reg & 63));
                    let lane = vdupq_n_u64((reg >> 6) as u64);
                    // Out-of-range registers match none of the four lanes.
                    let mask_lo = vandq_u64(vceqq_u64(lane, lanes_lo), bit);
                    let mask_hi = vandq_u64(vceqq_u64(lane, lanes_hi), bit);
                    lo = vorrq_u64(lo, vbicq_u64(vld1q_u64(incoming.add(target)), mask_lo));
                    hi = vorrq_u64(hi, vbicq_u64(vld1q_u64(incoming.add(target + 2)), mask_hi));
                    edge += 2;
                }
                let in_lo = vorrq_u64(lo, vld1q_u64(uses.add(row)));
                let in_hi = vorrq_u64(hi, vld1q_u64(uses.add(row + 2)));
                changed = vorrq_u64(changed, veorq_u64(lo, vld1q_u64(after.add(row))));
                changed = vorrq_u64(changed, veorq_u64(hi, vld1q_u64(after.add(row + 2))));
                changed = vorrq_u64(changed, veorq_u64(in_lo, vld1q_u64(incoming.add(row))));
                changed = vorrq_u64(changed, veorq_u64(in_hi, vld1q_u64(incoming.add(row + 2))));
                vst1q_u64(after.add(row), lo);
                vst1q_u64(after.add(row + 2), hi);
                vst1q_u64(incoming.add(row), in_lo);
                vst1q_u64(incoming.add(row + 2), in_hi);
            }
            if vmaxvq_u32(vreinterpretq_u32_u64(changed)) == 0 { return pass; }
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_accumulate(
    index: *const u32, ni: u32, value: *const u64, nv: u32,
    bins: *mut u64, nb: u32,
) -> u64 {
    if ni != nv { return u64::MAX; }
    unsafe {
        let mut i = 0usize;
        while i < ni as usize {
            let bin = *index.add(i);
            if bin >= nb { return i as u64; }
            let dst = bins.add(bin as usize);
            *dst = (*dst).wrapping_add(*value.add(i));
            i += 1;
        }
    }
    ni as u64
}
