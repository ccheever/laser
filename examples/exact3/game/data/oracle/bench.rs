mod k {
    include!(concat!(env!("S"), "/abi/gd.rs"));
}
use std::{hint::black_box, time::Instant};
fn rust(data: &[u8]) -> u64 {
    let mut h = exact_game_data::Hasher::new();
    h.raw(data);
    h.finish()
}
fn laser(data: &[u8]) -> u64 {
    k::gd_digest(data).unwrap()
}
fn sample(f: fn(&[u8]) -> u64, data: &[u8]) -> (u64, u128) {
    let start = Instant::now();
    let out = black_box(f(black_box(data)));
    (out, start.elapsed().as_nanos())
}
// sort-1M: order 2^20 (key, label) items by key, stably, through a
// warmed scratch. Rust runs shared_sort_by_key_with (pairs, sort,
// destination, in-place permutation). K runs gd_sort on (key, index)
// pairs; the adapter fills the pairs and gathers the items in order.
// One untimed warm-up each, then three pairs alternating first. The
// orders must be equal.
fn sort_rust(items: &mut Vec<(u64, u32)>, scratch: &mut exact_game_data::SortScratch) {
    exact_game_data::shared_sort_by_key_with(items, scratch, |p| p.0);
}
fn sort_k(items: &mut Vec<(u64, u32)>, pairs: &mut Vec<u64>, merge: &mut Vec<u64>) {
    let n = items.len();
    pairs.resize(2 * n, 0);
    merge.resize(2 * n, 0);
    for (i, item) in items.iter().enumerate() {
        pairs[2 * i] = item.0;
        pairs[2 * i + 1] = i as u64;
    }
    assert!(k::gd_sort(pairs, merge, false).unwrap());
    let sorted: Vec<_> = (0..n).map(|i| items[pairs[2 * i + 1] as usize]).collect();
    *items = sorted;
}
fn sorts() {
    println!("sort-1M keys first rust_ns k_ns");
    let mut seed = 0x9e3779b9u32;
    for spread in [5u64, u64::MAX] {
        let input: Vec<(u64, u32)> = (0..(1u32 << 20))
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let x = ((seed as u64) << 32) | seed.rotate_left(7) as u64;
                (if spread == u64::MAX { x } else { x % spread }, i)
            })
            .collect();
        let mut scratch = exact_game_data::SortScratch::new();
        let (mut pairs, mut merge) = (Vec::new(), Vec::new());
        let mut warm = input.clone();
        sort_rust(&mut warm, &mut scratch);
        let mut warm_k = input.clone();
        sort_k(&mut warm_k, &mut pairs, &mut merge);
        assert_eq!(warm, warm_k);
        for flip in [false, true, false] {
            let (mut a, mut b) = (input.clone(), input.clone());
            let mut time_rust = || {
                let start = Instant::now();
                sort_rust(black_box(&mut a), &mut scratch);
                start.elapsed().as_nanos()
            };
            let mut time_k = || {
                let start = Instant::now();
                sort_k(black_box(&mut b), &mut pairs, &mut merge);
                start.elapsed().as_nanos()
            };
            let (r, kk) = if flip {
                let kk = time_k();
                (time_rust(), kk)
            } else {
                let r = time_rust();
                (r, time_k())
            };
            assert_eq!(a, b);
            println!(
                "sort-1M {} {} {} {}",
                if spread == u64::MAX { "full" } else { "five" },
                if flip { "K" } else { "Rust" },
                r,
                kk
            );
        }
    }
}

fn main() {
    sorts();
    let data: Vec<_> = (0..(16u32 << 20))
        .map(|x| (x.wrapping_mul(0x9e3779b9) >> 24) as u8)
        .collect();
    println!("digest-16MiB first rust_ns k_ns digest");
    for flip in [false, true, false] {
        let (a, b) = if flip {
            let b = sample(laser, &data);
            (sample(rust, &data), b)
        } else {
            (sample(rust, &data), sample(laser, &data))
        };
        assert_eq!(a.0, b.0);
        println!(
            "digest-16MiB {} {} {} {:016x}",
            if flip { "K" } else { "Rust" },
            a.1,
            b.1,
            a.0
        );
    }
}
