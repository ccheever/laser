#![allow(unused_variables, unused_imports, dead_code)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
use std::{hint::black_box, time::Instant};
#[inline(never)]
fn flat(a: &mut [u32]) -> usize {
    let mut used = 0;
    for i in (0..a.len()).step_by(3) {
        if a[i + 1] > 0
            && a[i + 1] < a[i + 2]
            && !a[..used].chunks_exact(3).any(|x| x == &a[i..i + 3])
        {
            a.copy_within(i..i + 3, used);
            used += 3;
        }
    }
    used / 3
}
fn run(arm: usize) -> (u128, u64) {
    let plans = vec![(0..4)
        .map(|p| Plan {
            producer: p,
            batches: vec![Batch {
                spans: (0..64).map(|i| (i % 17, i % 17 + (i % 5).min(1))).collect(),
            }],
        })
        .collect::<Vec<_>>()];
    let mut words = Vec::with_capacity(768);
    let start = Instant::now();
    let mut digest = 0u64;
    for _ in 0..1024 {
        let mut feed = |p: u32, x: u32, y: u32| {
            digest = digest
                .wrapping_mul(37)
                .wrapping_add((p * 31 + x * 7 + y) as u64)
        };
        let input = black_box(&plans);
        if arm == 0 {
            for (p, x, y) in distinct(input) {
                feed(p as u32, x, y)
            }
        } else {
            words.clear();
            for plan in input.iter().flatten() {
                for batch in &plan.batches {
                    for &(x, y) in &batch.spans {
                        words.extend([plan.producer as u32, x, y]);
                    }
                }
            }
            let n = if arm == 1 {
                k::rc_zero_spans(&mut words).unwrap() as usize
            } else {
                flat(&mut words)
            };
            for row in words[..n * 3].chunks_exact(3) {
                feed(row[0], row[1], row[2]);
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
