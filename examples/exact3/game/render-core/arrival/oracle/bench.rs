#![allow(dead_code, unused_variables)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
fn run(arm: usize) -> (u128, u64) {
    let mut input = [0u32; 512];
    for (i, n) in input.iter_mut().enumerate() {
        *n = ((i * 97) % 311) as u32;
    }
    let start = Instant::now();
    let mut digest = 0u64;
    for _ in 0..128 {
        let input = black_box(&input);
        let mut feed = |n: u32| digest = digest.wrapping_mul(37).wrapping_add(n as u64);
        if arm == 0 {
            let mut set = exact_game_core::data::KeySet::new();
            for &owner in input {
                set.insert(owner);
            }
            while let Some(n) = set.pop_first() {
                feed(n)
            }
        } else {
            let mut ready = input.to_vec();
            if arm == 1 {
                let mut nodes = vec![0; ready.len() * 6];
                let n = k::rc_wait_drain(&mut ready, &mut nodes).unwrap() as usize;
                assert!(n <= ready.len());
                ready.truncate(n);
            } else {
                ready.sort_unstable();
                ready.dedup();
            }
            for n in ready {
                feed(n)
            }
        }
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        println!("{}", run(arm.parse().unwrap()).1);
        return;
    }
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
