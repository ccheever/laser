#![allow(dead_code, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
fn run(arm: usize) -> (u128, u64) {
    let input: Vec<_> = (0..1024u32).rev().map(|i| (2 * i + 1, i + 5)).collect();
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..32 {
        let source = black_box(input.clone());
        let mut consume = |word: u64| sum = sum.wrapping_mul(31).wrapping_add(word);
        if arm == 0 {
            let t = Counts::new(source);
            for x in 0..2048 {
                let (i, n) = t.next(black_box(x), 2048).unwrap();
                consume((u64::from(i) << 32) | u64::from(n))
            }
        } else {
            let mut packed: Vec<_> = source
                .iter()
                .map(|&(i, n)| (u64::from(i) << 32) | u64::from(n))
                .collect();
            if arm == 1 {
                let mut nodes = vec![0; packed.len() * 6];
                let mut t = k::rc_count_index(&packed, &mut nodes).unwrap();
                assert_eq!(t.code, 0);
                for x in 0..2048 {
                    t = k::rc_count_next(&t, &nodes, black_box(x), 2048, false).unwrap();
                    assert!(t.found);
                    consume(t.old);
                }
            } else {
                packed.sort_unstable();
                for x in 0..2048u32 {
                    let at = u64::from(black_box(x)) << 32;
                    let index = packed.partition_point(|&k| k < at);
                    let word = packed[index];
                    assert!((word >> 32) < 2048);
                    consume(word);
                }
            }
        }
    }
    (start.elapsed().as_nanos(), sum)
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
