#![allow(dead_code, non_snake_case)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
#[inline(never)]
fn flat(words: &[u64], dst: &mut [u32]) -> usize {
    assert!(words.len() <= 8 && dst.len() >= words.len() * 32);
    let mut n = 0;
    runs(words, |r| {
        dst[n] = (r.start as u32) | ((r.end as u32) << 16);
        n += 1;
    });
    n
}
fn run(arm: usize) -> (u128, u64) {
    let mut words = [[0u64; 8]; 64];
    let mut s = 112u64;
    for (i, row) in words.iter_mut().enumerate() {
        for word in row {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            *word = match i % 4 {
                0 => s,
                1 => s | (s >> 1),
                2 => 0xffff0000ffff0000,
                _ => s & (s >> 4),
            };
        }
    }
    let mut dst = [0; 256];
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 0..16384 {
        let page = black_box(&words[i % 64]);
        let mut feed = |v: u32| digest = digest.wrapping_mul(37).wrapping_add(v as u64);
        if arm == 0 {
            runs(page, |r| feed((r.start as u32) | ((r.end as u32) << 16)));
        } else {
            let n = if arm == 1 {
                k::rc_page_runs(page, &mut dst).unwrap() as usize
            } else {
                flat(page, &mut dst)
            };
            for &v in &dst[..n] {
                feed(v)
            }
        }
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    println!("sample,first,rust_ns,k_ns,flat_ns,digest");
    for i in 0..24 {
        let mut result = [(0, 0); 3];
        for j in 0..3 {
            let arm = (i + j) % 3;
            result[arm] = run(arm)
        }
        let [a, b, c] = result;
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        if i >= 3 {
            println!("{},{},{},{},{},{}", i - 3, i % 3, a.0, b.0, c.0, a.1)
        }
    }
}
