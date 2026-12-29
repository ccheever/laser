//! The same as share.lsrr with Rayon, each in the fastest way that I found. In a release build Rust checks no sum.
use rayon::prelude::*;
use std::slice::{from_raw_parts as r, from_raw_parts_mut as w};
const PART: usize = 65536;

fn counted(mut c: [u32; 256], part: &[u8]) -> [u32; 256] {
    for &x in part { c[x as usize] += 1 }
    c
}
fn position(part: &[u8], key: u8) -> Option<usize> {
    let mut at = 0;
    for b in part.chunks_exact(64) {
        if b.iter().fold(false, |any, &x| any | (x == key)) { break }
        at += 64;
    }
    part[at..].iter().position(|&x| x == key).map(|k| at + k)
}
#[no_mangle] pub unsafe extern "C" fn r_histogram(c: *mut u32, k: u32, p: *const u8, n: u32) {
    let c = w(c, k as usize);
    let got = r(p, n as usize).par_chunks(PART).fold(|| [0u32; 256], counted).reduce(|| [0u32; 256], |mut a, b| { for (x, y) in a.iter_mut().zip(b) { *x += y } a });
    for (x, y) in c.iter_mut().zip(got) { *x += y }
}
#[no_mangle] pub unsafe extern "C" fn r_sum(p: *const u32, n: u32) -> u64 { r(p, n as usize).par_iter().map(|&x| x as u64).sum() }
#[no_mangle] pub unsafe extern "C" fn r_sum_checked(p: *const u32, n: u32) -> u64 {
    r(p, n as usize).par_iter().try_fold(|| 0u64, |a, &x| a.checked_add(x as u64)).try_reduce(|| 0, |a, b| a.checked_add(b)).unwrap()
}
#[no_mangle] pub unsafe extern "C" fn r_sum_words(p: *const u64, n: u32) -> u64 {
    r(p, n as usize).par_iter().try_fold(|| 0u64, |a, &x| a.checked_add(x)).try_reduce(|| 0, |a, b| a.checked_add(b)).unwrap()
}
#[no_mangle] pub unsafe extern "C" fn r_highest(p: *const u32, n: u32) -> u32 { r(p, n as usize).par_iter().copied().reduce(|| 0, |a, b| a.max(b)) }
#[no_mangle] pub unsafe extern "C" fn r_find(p: *const u8, n: u32, key: u8) -> u32 {
    r(p, n as usize).par_iter().position_first(|&x| x == key).map_or(n, |k| k as u32)
}
#[no_mangle] pub unsafe extern "C" fn r_find_parts(p: *const u8, n: u32, key: u8) -> u32 {
    r(p, n as usize).par_chunks(PART).enumerate().find_map_first(|(k, c)| c.iter().position(|&x| x == key).map(|i| k * PART + i)).map_or(n, |k| k as u32)
}
#[no_mangle] pub unsafe extern "C" fn r_find_fast(p: *const u8, n: u32, key: u8) -> u32 {
    r(p, n as usize).par_chunks(PART).enumerate().find_map_first(|(k, c)| position(c, key).map(|i| k * PART + i)).map_or(n, |k| k as u32)
}
