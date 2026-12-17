#![cfg_attr(not(checked), no_std)]
// Rust 1.99.1, native Darwin arm64. All buffers follow abi.h's validity contract.
use core::ptr::{read, write, write_bytes};

unsafe extern "C" {
    fn lease(words: u64) -> *mut u64;
    fn release(p: *mut u64);
}

#[derive(Clone, Copy)]
struct Index {
    buckets: *mut u64,
    order: *mut u64,
    n: usize,
    used: usize,
}

impl Index {
    #[inline(always)]
    unsafe fn load(s: *mut u64) -> Self {
        unsafe {
            Self {
                buckets: read(s) as *mut u64,
                order: read(s.add(1)) as *mut u64,
                n: read(s.add(2)) as usize,
                used: read(s.add(3)) as usize,
            }
        }
    }

    #[inline(always)]
    unsafe fn fields(self, key: usize) -> (*mut u64, *mut u64) {
        unsafe {
            #[cfg(column)]
            { (self.buckets.add(key), self.buckets.add(self.n + key)) }
            #[cfg(not(column))]
            { (self.buckets.add(key * 2), self.buckets.add(key * 2 + 1)) }
        }
    }

    // Caller has checked key<n. A zero count is the sole membership marker.
    #[inline(always)]
    unsafe fn add<const EARLY_TOTAL: bool>(&mut self, key: usize, amount: u64, events: u64) {
        unsafe {
            let (total, count) = self.fields(key);
            // Pair row loads in the scalar loop; shorten live ranges in the
            // unrolled loop, which otherwise spills callee-saved registers.
            let previous = if EARLY_TOTAL { read(total) } else { 0 };
            let c = read(count);
            if c == 0 {
                write(self.order.add(self.used), key as u64);
                self.used += 1;
            }
            let previous = if EARLY_TOTAL { previous } else { read(total) };
            write(total, previous.wrapping_add(amount));
            write(count, c.wrapping_add(events));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_init(s: *mut u64, n: u32) -> u64 {
    unsafe {
        if n == 0 || n > 65536 || read(s) != 0 { return 2; }
        let first = lease(2 * n as u64);
        if first.is_null() { return 0; }
        let second = lease(n as u64);
        if second.is_null() {
            release(first);
            return 0;
        }
        write_bytes(first, 0, 2 * n as usize);
        write(s, first as u64);
        write(s.add(1), second as u64);
        write(s.add(2), n as u64);
        write(s.add(3), 0);
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_give(dst: *mut u64, src: *mut u64) -> u64 {
    unsafe {
        if read(src) == 0 || read(dst) != 0 { return 0; }
        core::ptr::copy_nonoverlapping(src, dst, 4);
        write_bytes(src, 0, 4);
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_drop(s: *mut u64) -> u64 {
    unsafe {
        if read(s) == 0 { return 0; }
        release(read(s.add(1)) as *mut u64);
        release(read(s) as *mut u64);
        write_bytes(s, 0, 4);
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_feed(
    s: *mut u64, keys: *const u32, m: u32, amounts: *const u64, k: u32,
) -> u64 {
    unsafe {
        if read(s) == 0 || m != k { return u64::MAX; }
        let mut index = Index::load(s);
        let mut j = 0usize;
        while j < m as usize {
            let key = read(keys.add(j)) as usize;
            if key >= index.n { break; }
            index.add::<true>(key, read(amounts.add(j)), 1);
            j += 1;
        }
        write(s.add(3), index.used as u64);
        j as u64
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_fast(
    s: *mut u64, keys: *const u32, m: u32, amounts: *const u64, k: u32,
) -> u64 {
    unsafe {
        if read(s) == 0 || m != k { return u64::MAX; }
        let mut index = Index::load(s);
        let mut j = 0usize;
        // Four ordered events per iteration. Coalesce all-equal groups: totals
        // wrap, counts cannot overflow, and no calls expose intermediate edits.
        while j + 4 <= m as usize {
            let a = read(keys.add(j)) as usize;
            if a >= index.n { break; }
            let b = read(keys.add(j + 1)) as usize;
            let c = read(keys.add(j + 2)) as usize;
            let d = read(keys.add(j + 3)) as usize;
            if a == b && a == c && a == d {
                let sum = read(amounts.add(j)).wrapping_add(read(amounts.add(j + 1)))
                    .wrapping_add(read(amounts.add(j + 2)))
                    .wrapping_add(read(amounts.add(j + 3)));
                index.add::<false>(a, sum, 4);
                j += 4;
                continue;
            }
            index.add::<false>(a, read(amounts.add(j)), 1);
            if b >= index.n { j += 1; break; }
            index.add::<false>(b, read(amounts.add(j + 1)), 1);
            if c >= index.n { j += 2; break; }
            index.add::<false>(c, read(amounts.add(j + 2)), 1);
            if d >= index.n { j += 3; break; }
            index.add::<false>(d, read(amounts.add(j + 3)), 1);
            j += 4;
        }
        while j < m as usize {
            let key = read(keys.add(j)) as usize;
            if key >= index.n { break; }
            index.add::<false>(key, read(amounts.add(j)), 1);
            j += 1;
        }
        write(s.add(3), index.used as u64);
        j as u64
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_dump(s: *mut u64, out: *mut u64, capacity: u32) -> u64 {
    unsafe {
        if read(s) == 0 { return u64::MAX; }
        let index = Index::load(s);
        let len = core::cmp::min(index.used, capacity as usize / 3);
        let mut j = 0;
        while j < len {
            let key = read(index.order.add(j)) as usize;
            let (total, count) = index.fields(key);
            let t = read(total);
            let c = read(count);
            write(out.add(3 * j), key as u64);
            write(out.add(3 * j + 1), t);
            write(out.add(3 * j + 2), c);
            j += 1;
        }
        len as u64
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn idx_mix(a: u64, b: u64) -> u64 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let result: u64;
        core::arch::asm!("eor x9, {a}, {b}", a = in(reg) a, b = in(reg) b,
            out("x9") result, options(pure, nomem, nostack));
        result
    }
    #[cfg(not(target_arch = "aarch64"))]
    { a ^ b }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_digest(s: *mut u64, seed: u64) -> u64 {
    unsafe {
        if read(s) == 0 { return u64::MAX; }
        let index = Index::load(s);
        let mut h = seed;
        let mut j = 0;
        while j < index.used {
            let key = read(index.order.add(j)) as usize;
            let (total, count) = index.fields(key);
            let t = read(total);
            let c = read(count);
            h = idx_mix(h.wrapping_add(t), key as u64).wrapping_add(c);
            j += 1;
        }
        h
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_lookup(
    s: *mut u64, keys: *const u32, m: u32, out: *mut u64, cap: u32,
) -> u64 {
    unsafe {
        if read(s) == 0 || cap < m { return u64::MAX; }
        let index = Index::load(s);
        let mut j = 0;
        while j < m as usize {
            let key = read(keys.add(j)) as usize;
            if key >= index.n { break; }
            let (total, count) = index.fields(key);
            write(out.add(j), read(total).wrapping_add(read(count)));
            j += 1;
        }
        j as u64
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_take(s: *mut u64, out: *mut u64, cap: u32) -> u64 {
    unsafe {
        if read(s) == 0 { return u64::MAX; }
        let index = Index::load(s);
        let len = core::cmp::min(index.used, cap as usize / 3);
        let mut j = 0;
        while j < len {
            let key = read(index.order.add(index.used - 1 - j)) as usize;
            let (total, count) = index.fields(key);
            let t = read(total);
            let c = read(count);
            write(out.add(3 * j), key as u64);
            write(out.add(3 * j + 1), t);
            write(out.add(3 * j + 2), c);
            write(total, 0);
            write(count, 0);
            j += 1;
        }
        write(s.add(3), (index.used - len) as u64);
        len as u64
    }
}
// Frozen-API additions. All pointer ownership and disjointness preconditions
// are supplied by the C caller; these raw pointers are not Rust owners.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_merge(dst: *mut u64, src: *mut u64) -> u64 {
    unsafe {
        if read(dst) == 0 || read(src) == 0 { return 2; }
        let mut destination = Index::load(dst);
        let source = Index::load(src);
        // Complete preflight before touching either allocation or state slot.
        let mut j = 0;
        while j < source.used {
            if read(source.order.add(j)) as usize >= destination.n { return 0; }
            j += 1;
        }
        j = 0;
        while j < source.used {
            let key = read(source.order.add(j)) as usize;
            let (total, count) = source.fields(key);
            destination.add::<true>(key, read(total), read(count));
            j += 1;
        }
        write(dst.add(3), destination.used as u64);
        release(source.order);
        release(source.buckets);
        write_bytes(src, 0, 4);
        1
    }
}

#[cfg(not(checked))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_merge_fast(dst: *mut u64, src: *mut u64) -> u64 {
    unsafe {
        if read(dst) == 0 || read(src) == 0 { return 2; }
        let mut destination = Index::load(dst);
        let source = Index::load(src);
        // Valid source states contain only keys below source.n. The common
        // equal-capacity case therefore needs no validation traversal.
        if cfg!(preflight) || source.n > destination.n {
            let mut j = 0;
            while j + 2 <= source.used {
                let a = read(source.order.add(j)) as usize;
                let b = read(source.order.add(j + 1)) as usize;
                if a >= destination.n || b >= destination.n { return 0; }
                j += 2;
            }
            if j < source.used && read(source.order.add(j)) as usize >= destination.n {
                return 0;
            }
        }
        let mut j = 0;
        // Load two independent source buckets ahead of ordered destination
        // updates. Source insertion order contains no repeated keys.
        while j + 2 <= source.used {
            let a = read(source.order.add(j)) as usize;
            let b = read(source.order.add(j + 1)) as usize;
            let (at, ac) = source.fields(a);
            let (bt, bc) = source.fields(b);
            let av = read(at);
            let an = read(ac);
            let bv = read(bt);
            let bn = read(bc);
            destination.add::<false>(a, av, an);
            destination.add::<false>(b, bv, bn);
            j += 2;
        }
        if j < source.used {
            let key = read(source.order.add(j)) as usize;
            let (total, count) = source.fields(key);
            destination.add::<false>(key, read(total), read(count));
        }
        write(dst.add(3), destination.used as u64);
        release(source.order);
        release(source.buckets);
        write_bytes(src, 0, 4);
        1
    }
}

#[cfg(checked)]
#[repr(C)]
#[derive(Default)]
struct Slot {
    data: Option<core::ptr::NonNull<u64>>,
    order: Option<core::ptr::NonNull<u64>>,
    n: u64,
    used: u64,
}

#[cfg(checked)]
fn transfer(dst: &mut Slot, src: &mut Slot, cancel: u32) -> u64 {
    if dst.data.is_some() || src.data.is_none() { return 2; }
    let held = core::mem::take(src);
    if cancel != 0 {
        *src = held;
        return 3;
    }
    *dst = held;
    1
}

#[cfg(checked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_transfer(dst: *mut u64, src: *mut u64, cancel: u32) -> u64 {
    const { assert!(core::mem::size_of::<Slot>() == 32); }
    unsafe { transfer(&mut *dst.cast(), &mut *src.cast(), cancel) }
}

#[cfg(not(checked))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_transfer(dst: *mut u64, src: *mut u64, cancel: u32) -> u64 {
    unsafe {
        if read(dst) != 0 || read(src) == 0 { return 2; }
        // Explicit first take precedes cancellation in the source. With no
        // observers, optimizing away this temporary zero/restore is legal.
        let first = core::ptr::replace(src, 0);
        if cancel != 0 {
            write(src, first);
            return 3;
        }
        let second = core::ptr::replace(src.add(1), 0);
        let n = read(src.add(2));
        let used = read(src.add(3));
        write(dst, first);
        write(dst.add(1), second);
        write(dst.add(2), n);
        write(dst.add(3), used);
        write(src.add(2), 0);
        write(src.add(3), 0);
        1
    }
}

#[inline(always)]
unsafe fn revise_total(total: *mut u64, delta: u64) {
    unsafe { write(total, read(total).wrapping_add(delta)); }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_revise(s: *mut u64, key: u32, delta: u64) -> u64 {
    unsafe {
        if read(s) == 0 { return 0; }
        let index = Index::load(s);
        if key as usize >= index.n { return 0; }
        let (total, count) = index.fields(key as usize);
        if read(count) == 0 { return 0; }
        let old = read(total);
        revise_total(total, delta);
        let new = read(total);
        old ^ new
    }
}

// @ref LLP 0049.009#comparison — same thin host descriptors. The second
// fast arm converts at the ABI, then uses safe slices throughout the fold.
#[cfg(checked)]
fn slice_fold(dst: &mut [u64], order: &mut [u64], used: &mut u64,
                 source: &[u64], keys: &[u64], count: usize) -> bool {
    let dn = order.len();
    let keys = &keys[..count];
    let limit = dn.min(source.len()/2);
    if keys.iter().any(|&k| k >= limit as u64) { return false; }
    let fields = |k: usize, n: usize| {
        if cfg!(column) { (k, n+k) } else { (k*2, k*2+1) }
    };
    let mut add = |key: u64| {
        let (t, c) = fields(key as usize, dn);
        let (u, v) = fields(key as usize, source.len()/2);
        if dst[c] == 0 {
            order[*used as usize] = key;
            *used += 1;
        }
        dst[t] = dst[t].wrapping_add(source[u]);
        dst[c] = dst[c].wrapping_add(source[v]);
    };
    let mut it = keys.chunks_exact(2);
    for pair in it.by_ref() { add(pair[0]); add(pair[1]); }
    if let Some(&tail) = it.remainder().first() { add(tail); }
    true
}

#[cfg(checked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_merge_fast(dst: *mut u64, src: *mut u64) -> u64 {
    use core::slice::{from_raw_parts as view, from_raw_parts_mut as edit};
    unsafe {
        if read(dst) == 0 || read(src) == 0 { return 2; }
        let d = Index::load(dst);
        let s = Index::load(src);
        let mut used = d.used as u64;
        if !slice_fold(edit(d.buckets, 2*d.n), edit(d.order, d.n), &mut used,
                          view(s.buckets, 2*s.n), view(s.order, s.n), s.used) {
            return 0;
        }
        write(dst.add(3), used);
        idx_drop(src)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn idx_handoff(dst: *mut u64, scratch: *mut u64,
                                     src: *mut u64, cancel: u32) -> u64 {
    unsafe {
        if read(dst) == 0 { return 2; }
        let moved = idx_transfer(scratch, src, cancel);
        if moved != 1 { return moved; }
        let r = idx_merge_fast(dst, scratch);
        if r != 1 {
            // Established scratch ownership allows infallible restoration.
            core::ptr::copy_nonoverlapping(scratch, src, 4);
            write_bytes(scratch, 0, 4);
        }
        r
    }
}
