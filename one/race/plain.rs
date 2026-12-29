//! The eight small programs as anybody would write them in Rust. `r/control/README.md` says what they are for.
use std::slice::{from_raw_parts as lent, from_raw_parts_mut as lent_mut};

#[no_mangle]
pub unsafe extern "C" fn find(p: *const u8, n: u32) -> u32 {
    lent(p, n as usize).iter().position(|&c| c == b'"' || c == b'\\' || c < 32).map_or(n, |i| i as u32)
}

#[no_mangle]
pub unsafe extern "C" fn count(p: *const u8, n: u32) -> u32 {
    lent(p, n as usize).iter().filter(|&&c| c == b'\n').count() as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pixel { r: u8, g: u8, b: u8, a: u8 }

fn mix(x: u8, y: u8, a: u8) -> u8 {
    let t = x as u32 * a as u32 + y as u32 * (255 - a) as u32 + 128;
    ((t + (t >> 8)) >> 8) as u8
}

#[no_mangle]
pub unsafe extern "C" fn blend(to: *mut Pixel, n: u32, from: *const Pixel, m: u32) {
    assert_eq!(n, m);
    for (q, p) in lent_mut(to, n as usize).iter_mut().zip(lent(from, m as usize)) {
        *q = Pixel { r: mix(p.r, q.r, p.a), g: mix(p.g, q.g, p.a), b: mix(p.b, q.b, p.a), a: mix(255, q.a, p.a) };
    }
}

#[no_mangle]
pub unsafe extern "C" fn total(p: *const u32, n: u32) -> u64 {
    lent(p, n as usize).iter().map(|&x| x as u64).sum()
}

#[no_mangle]
pub unsafe extern "C" fn adds(to: *mut u32, n: u32, a: *const u32, an: u32, b: *const u32, bn: u32) {
    assert!(n == an && an == bn);
    for ((to, &a), &b) in lent_mut(to, n as usize).iter_mut().zip(lent(a, n as usize)).zip(lent(b, n as usize)) {
        *to = a.checked_add(b).expect("the sum does not fit");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cell { kind: u8, line: u8, width: u16, start: u32 }

#[no_mangle]
pub unsafe extern "C" fn cells(p: *const Cell, n: u32, kind: u8) -> u64 {
    lent(p, n as usize).iter().filter(|c| c.kind == kind).map(|c| c.width as u64).sum()
}

#[no_mangle]
pub unsafe extern "C" fn lookup(keys: *const u64, n: u32, wanted: *const u64, m: u32) -> u64 {
    let keys = lent(keys, n as usize);
    lent(wanted, m as usize).iter().map(|w| keys.partition_point(|k| k < w) as u64).sum()
}

#[no_mangle]
pub unsafe extern "C" fn machine(code: *const u32, n: u32, memory: *mut i64, m: u32) -> i64 {
    run(lent(code, n as usize), lent_mut(memory, m as usize))
}

fn skip(at: usize, c: usize) -> usize {
    at.wrapping_add_signed(c as u8 as i8 as isize)
}

fn run(code: &[u32], memory: &mut [i64]) -> i64 {
    let mut r = [0i64; 256];
    let mut at = 0;
    while let Some(&w) = code.get(at) {
        let (a, b, c) = ((w >> 8 & 255) as usize, (w >> 16 & 255) as usize, (w >> 24) as usize);
        at += 1;
        match w & 255 {
            0 => return r[a],
            1 => r[a] = (w >> 16) as i64,
            2 => r[a] = r[b],
            3 => r[a] = r[b].wrapping_add(r[c]),
            4 => r[a] = r[b].wrapping_sub(r[c]),
            5 => r[a] = r[b].wrapping_mul(r[c]),
            6 if r[c] <= 0 => return -2,
            6 => r[a] = r[b] % r[c],
            7 => r[a] = r[b] >> (c & 63),
            8 => if r[a] < r[b] { at = skip(at, c) },
            9 => if r[a] == r[b] { at = skip(at, c) },
            10 => at = (w >> 16) as usize,
            11 => match usize::try_from(r[b]).ok().and_then(|i| memory.get(i)) {
                Some(&x) => r[a] = x,
                None => return -3,
            },
            12 => match usize::try_from(r[b]).ok().and_then(|i| memory.get_mut(i)) {
                Some(x) => *x = r[a],
                None => return -3,
            },
            13 => match (usize::try_from(r[a]), usize::try_from(r[b])) {
                (Ok(from), Ok(to)) if from <= to && to <= memory.len() => memory[from..to].fill(r[c]),
                _ => return -3,
            },
            _ => return -4,
        }
    }
    -1
}
