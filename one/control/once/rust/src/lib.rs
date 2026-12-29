//! The same as once.lsrr with Rayon: same algorithms, same sizes at which one core goes on alone.
use rayon::prelude::*;
use std::slice::{from_raw_parts as r, from_raw_parts_mut as w};

fn small(xs: &mut [u32]) {
    for i in 1..xs.len() {
        let x = xs[i];
        let mut k = i;
        while k > 0 && xs[k - 1] > x {
            xs[k] = xs[k - 1];
            k -= 1;
        }
        xs[k] = x;
    }
}
fn split(xs: &mut [u32]) -> usize {
    let (last, half) = (xs.len() - 1, xs.len() / 2);
    if xs[half] < xs[0] { xs.swap(0, half) }
    if xs[last] < xs[0] { xs.swap(0, last) }
    if xs[last] < xs[half] { xs.swap(half, last) }
    xs.swap(half, last);
    let mid = xs[last];
    let mut n = 0;
    for i in 0..last {
        let x = xs[i];
        xs[i] = xs[n];
        xs[n] = x;
        n += (x < mid) as usize;
    }
    xs.swap(n, last);
    n
}
fn one_core(xs: &mut [u32]) {
    if xs.len() <= 24 { return small(xs) }
    let p = split(xs);
    let (a, b) = xs.split_at_mut(p);
    one_core(a);
    one_core(&mut b[1..]);
}
fn sort(xs: &mut [u32]) {
    if xs.len() < 5000 { return one_core(xs) }
    let p = split(xs);
    let (a, b) = xs.split_at_mut(p);
    rayon::join(|| sort(a), || sort(&mut b[1..]));
}
fn sum(xs: &[u32]) -> u64 {
    if xs.len() < 65536 { return xs.iter().map(|&x| x as u64).sum() }
    let (a, b) = xs.split_at(xs.len() / 2);
    let (a, b) = rayon::join(|| sum(a), || sum(b));
    a + b
}
fn blur_row(row: &mut [u8], from: &[u8], y: usize, wide: usize) {
    let at = y * wide;
    let mid = &from[at..at + wide];
    if y == 0 || from.len() - at < 2 * wide || wide < 3 { return row.copy_from_slice(mid) }
    let (up, down) = (&from[at - wide..at], &from[at + wide..at + 2 * wide]);
    let (row, up, down, mid) = (&mut row[..wide], &up[..wide], &down[..wide], &mid[..wide]); // so that no check is left in the loop
    row[0] = mid[0];
    row[wide - 1] = mid[wide - 1];
    for (((to, &u), &d), m) in row[1..wide - 1].iter_mut().zip(&up[1..]).zip(&down[1..]).zip(mid.windows(3)) {
        *to = ((u as u32 + d as u32 + m[0] as u32 + m[2] as u32 + 4 * m[1] as u32) >> 3) as u8;
    }
}
#[no_mangle] pub unsafe extern "C" fn r_sort(p: *mut u32, n: u32) { sort(w(p, n as usize)) }
#[no_mangle] pub unsafe extern "C" fn r_sort_std(p: *mut u32, n: u32) { w(p, n as usize).par_sort_unstable() }
#[no_mangle] pub unsafe extern "C" fn r_sum(p: *const u32, n: u32) -> u64 { sum(r(p, n as usize)) }
#[no_mangle] pub unsafe extern "C" fn r_sum_std(p: *const u32, n: u32) -> u64 { r(p, n as usize).par_iter().map(|&x| x as u64).sum() }
#[no_mangle] pub unsafe extern "C" fn r_blur(to: *mut u8, n: u32, from: *const u8, m: u32, wide: u32) {
    let (to, from, wide) = (w(to, n as usize), r(from, m as usize), wide as usize);
    assert!(to.len() == from.len() && to.len() % wide == 0);
    to.par_chunks_mut(wide).enumerate().for_each(|(y, row)| blur_row(row, from, y, wide));
}
