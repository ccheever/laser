//! The same eight, as fast as I can make them in Rust, with vector instructions by hand where that helps.
use std::arch::aarch64::*;
use std::slice::{from_raw_parts as lent, from_raw_parts_mut as lent_mut};

#[inline(always)]
unsafe fn hits(v: uint8x16_t) -> uint8x16_t {
    let quote = vceqq_u8(v, vdupq_n_u8(b'"'));
    let slash = vceqq_u8(v, vdupq_n_u8(b'\\'));
    vorrq_u8(vorrq_u8(quote, slash), vcltq_u8(v, vdupq_n_u8(32)))
}

/// Four bits for each byte, in order.
#[inline(always)]
unsafe fn bits(m: uint8x16_t) -> u64 {
    vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(m), 4)), 0)
}

#[no_mangle]
pub unsafe extern "C" fn find(p: *const u8, n: u32) -> u32 {
    let n = n as usize;
    let mut i = 0;
    while n - i >= 64 {
        let (a, b) = (hits(vld1q_u8(p.add(i))), hits(vld1q_u8(p.add(i + 16))));
        let (c, d) = (hits(vld1q_u8(p.add(i + 32))), hits(vld1q_u8(p.add(i + 48))));
        if vmaxvq_u8(vorrq_u8(vorrq_u8(a, b), vorrq_u8(c, d))) != 0 { break }
        i += 64;
    }
    while n - i >= 16 {
        let m = bits(hits(vld1q_u8(p.add(i))));
        if m != 0 { return (i as u32) + m.trailing_zeros() / 4 }
        i += 16;
    }
    if i == n { return n as u32 }
    if n >= 16 {
        // The last sixteen again. Those that were seen before had no hit.
        let m = bits(hits(vld1q_u8(p.add(n - 16))));
        return if m != 0 { n as u32 - 16 + m.trailing_zeros() / 4 } else { n as u32 };
    }
    if n >= 8 {
        // The first eight and the last eight, which may overlap.
        let m = bits(hits(vcombine_u8(vld1_u8(p), vld1_u8(p.add(n - 8)))));
        if m == 0 { return n as u32 }
        let k = m.trailing_zeros() / 4;
        return if k < 8 { k } else { n as u32 - 16 + k };
    }
    for i in 0..n {
        let c = *p.add(i);
        if c == b'"' || c == b'\\' || c < 32 { return i as u32 }
    }
    n as u32
}

#[no_mangle]
pub unsafe extern "C" fn count(p: *const u8, n: u32) -> u32 {
    let (n, line) = (n as usize, vdupq_n_u8(b'\n'));
    let (mut i, mut sum) = (0, 0);
    while n - i >= 64 {
        let mut some = [vdupq_n_u8(0); 4];
        for _ in 0..((n - i) / 64).min(255) {
            for (k, s) in some.iter_mut().enumerate() { *s = vsubq_u8(*s, vceqq_u8(vld1q_u8(p.add(i + 16 * k)), line)) }
            i += 64;
        }
        for s in some { sum += vaddlvq_u8(s) as u32 }
    }
    while n - i >= 16 {
        sum += vaddvq_u8(vnegq_s8_(vceqq_u8(vld1q_u8(p.add(i)), line))) as u32;
        i += 16;
    }
    while i < n {
        sum += (*p.add(i) == b'\n') as u32;
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn vnegq_s8_(m: uint8x16_t) -> uint8x16_t { vreinterpretq_u8_s8(vnegq_s8(vreinterpretq_s8_u8(m))) }

#[inline(always)]
unsafe fn mix16(x: uint8x16_t, y: uint8x16_t, a: uint8x16_t) -> uint8x16_t {
    let b = vmvnq_u8(a);
    let low = vmlal_u8(vmull_u8(vget_low_u8(x), vget_low_u8(a)), vget_low_u8(y), vget_low_u8(b));
    let high = vmlal_high_u8(vmull_high_u8(x, a), y, b);
    vcombine_u8(vraddhn_u16(low, vrshrq_n_u16(low, 8)), vraddhn_u16(high, vrshrq_n_u16(high, 8)))
}

fn mix(x: u8, y: u8, a: u8) -> u8 {
    let t = x as u32 * a as u32 + y as u32 * (255 - a) as u32 + 128;
    ((t + (t >> 8)) >> 8) as u8
}

#[no_mangle]
pub unsafe extern "C" fn blend(to: *mut u8, n: u32, from: *const u8, m: u32) {
    assert_eq!(n, m);
    let (n, mut i) = (n as usize, 0);
    while n - i >= 16 {
        let (p, q) = (vld4q_u8(from.add(4 * i)), vld4q_u8(to.add(4 * i)));
        let mixed = uint8x16x4_t(mix16(p.0, q.0, p.3), mix16(p.1, q.1, p.3), mix16(p.2, q.2, p.3), mix16(vdupq_n_u8(255), q.3, p.3));
        vst4q_u8(to.add(4 * i), mixed);
        i += 16;
    }
    while i < n {
        let (p, q) = (from.add(4 * i), to.add(4 * i));
        let a = *p.add(3);
        for k in 0..3 { *q.add(k) = mix(*p.add(k), *q.add(k), a) }
        *q.add(3) = mix(255, *q.add(3), a);
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn total(p: *const u32, n: u32) -> u64 {
    let (n, mut i, mut s) = (n as usize, 0, [vdupq_n_u64(0); 4]);
    while n - i >= 16 {
        for (k, s) in s.iter_mut().enumerate() { *s = vpadalq_u32(*s, vld1q_u32(p.add(i + 4 * k))) }
        i += 16;
    }
    let mut sum = vaddvq_u64(vaddq_u64(vaddq_u64(s[0], s[1]), vaddq_u64(s[2], s[3])));
    while i < n {
        sum += *p.add(i) as u64;
        i += 1;
    }
    sum
}

#[no_mangle]
pub unsafe extern "C" fn adds(to: *mut u32, n: u32, a: *const u32, an: u32, b: *const u32, bn: u32) {
    assert!(n == an && an == bn);
    let (n, mut i, mut bad) = (n as usize, 0, vdupq_n_u32(0));
    while n - i >= 16 {
        for k in 0..4 {
            let x = vld1q_u32(a.add(i + 4 * k));
            let sum = vaddq_u32(x, vld1q_u32(b.add(i + 4 * k)));
            bad = vorrq_u32(bad, vcltq_u32(sum, x));
            vst1q_u32(to.add(i + 4 * k), sum);
        }
        i += 16;
    }
    let mut over = vmaxvq_u32(bad) != 0;
    while i < n {
        let (sum, o) = (*a.add(i)).overflowing_add(*b.add(i));
        *to.add(i) = sum;
        over |= o;
        i += 1;
    }
    assert!(!over, "a sum does not fit");
}

#[no_mangle]
pub unsafe extern "C" fn cells(p: *const u8, n: u32, kind: u8) -> u64 {
    let (n, mut i, mut sum) = (n as usize, 0, 0u64);
    let (kinds, low) = (vdupq_n_u16(kind as u16), vdupq_n_u16(255));
    while n - i >= 8 {
        let mut some = vdupq_n_u32(0);
        for _ in 0..((n - i) / 8).min(30_000) {
            let c = vld4q_u16(p.add(8 * i) as *const u16);
            some = vpadalq_u16(some, vandq_u16(c.1, vceqq_u16(vandq_u16(c.0, low), kinds)));
            i += 8;
        }
        sum += vaddlvq_u32(some);
    }
    while i < n {
        if *p.add(8 * i) == kind { sum += (p.add(8 * i + 2) as *const u16).read_unaligned() as u64 }
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn soon(p: *const u64) {
    std::arch::asm!("prfm pldl1keep, [{}]", in(reg) p, options(nostack, readonly, preserves_flags));
}

const AT_ONCE: usize = 32;

#[no_mangle]
pub unsafe extern "C" fn lookup(keys: *const u64, n: u32, wanted: *const u64, m: u32) -> u64 {
    let (keys, wanted, mut sum) = (lent(keys, n as usize), lent(wanted, m as usize), 0);
    if keys.is_empty() { return 0 }
    let mut groups = wanted.chunks_exact(AT_ONCE);
    for some in &mut groups {
        let (mut at, mut n) = ([0usize; AT_ONCE], keys.len());
        while n > 1 {
            let half = n / 2;
            n -= half;
            for (at, &w) in at.iter_mut().zip(some) {
                *at = std::hint::select_unpredictable(*keys.get_unchecked(*at + half - 1) < w, *at + half, *at);
                soon(keys.as_ptr().add(*at + n / 2 - (n > 1) as usize));
            }
        }
        for (at, &w) in at.iter().zip(some) { sum += *at as u64 + (*keys.get_unchecked(*at) < w) as u64 }
    }
    sum + groups.remainder().iter().map(|w| keys.partition_point(|k| k < w) as u64).sum::<u64>()
}

#[no_mangle]
pub unsafe extern "C" fn machine(code: *const u32, n: u32, memory: *mut i64, m: u32) -> i64 {
    run(lent(code, n as usize), lent_mut(memory, m as usize))
}

#[cold]
#[inline(never)]
fn fill(memory: &mut [i64], from: i64, to: i64, x: i64) -> bool {
    match (usize::try_from(from), usize::try_from(to)) {
        (Ok(from), Ok(to)) if from <= to && to <= memory.len() => memory[from..to].fill(x),
        _ => return false,
    }
    true
}

fn run(code: &[u32], memory: &mut [i64]) -> i64 {
    let mut r = [0i64; 256];
    let mut at = 0u32;
    while (at as usize) < code.len() {
        let w = code[at as usize];
        let (a, b, c) = ((w >> 8) as u8 as usize, (w >> 16) as u8 as usize, (w >> 24) as usize);
        let go = (at + 1).wrapping_add_signed((w as i32) >> 24);
        at += 1;
        match w as u8 {
            0 => return r[a],
            1 => r[a] = (w >> 16) as i64,
            2 => r[a] = r[b],
            3 => r[a] = r[b].wrapping_add(r[c]),
            4 => r[a] = r[b].wrapping_sub(r[c]),
            5 => r[a] = r[b].wrapping_mul(r[c]),
            6 => {
                if r[c] <= 0 { return -2 }
                r[a] = r[b] % r[c];
            }
            7 => r[a] = r[b] >> (c & 63),
            8 => at = if r[a] < r[b] { go } else { at },
            9 => at = if r[a] == r[b] { go } else { at },
            10 => at = w >> 16,
            // A negative number is a large one here, so one question is enough.
            11 => match memory.get(r[b] as u64 as usize) {
                Some(&x) => r[a] = x,
                None => return -3,
            },
            12 => match memory.get_mut(r[b] as u64 as usize) {
                Some(x) => *x = r[a],
                None => return -3,
            },
            13 => if !fill(memory, r[a], r[b], r[c]) { return -3 },
            _ => return -4,
        }
    }
    -1
}
