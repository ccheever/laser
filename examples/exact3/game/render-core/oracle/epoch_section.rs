// Time generation policy and restore. No device or frame allocation in
// any arm. The full public API comparison exercises allocation separately.
#![allow(dead_code)]
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
fn run<const ARM: usize>() -> (u128, u64) {
    let mut epoch = k::rc_device_epoch(1).unwrap();
    let mut current = 1u32;
    let mut newest = 1u32;
    let mut next = 1u32 << 20;
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 1..=131072u32 {
        let generation = black_box(if i & 3 == 2 { i - 1 } else { i });
        let format = black_box(i % 3);
        let valid = if ARM == 0 {
            if !matches!(format, 0 | 1) {
                1
            } else if generation <= newest {
                2
            } else {
                0
            }
        } else if ARM == 1 {
            k::rc_device_retarget(epoch, generation, format == 0, format == 1, false).unwrap()
        } else if format >= 2 {
            1
        } else if generation <= epoch.newest {
            2
        } else {
            0
        };
        if valid == 0 || i % 7 == 0 {
            if ARM == 0 {
                current = generation;
                newest = newest.max(generation);
                next = 1 << 20;
            } else if ARM == 1 {
                k::rc_device_restore(&mut epoch, generation).unwrap();
            } else {
                epoch.current = generation;
                epoch.newest = epoch.newest.max(generation);
                epoch.next = 1 << 20;
            }
        }
        let (a, b, c) = if ARM == 0 {
            (current, newest, next)
        } else {
            (epoch.current, epoch.newest, epoch.next)
        };
        digest = digest.wrapping_mul(1099511628211) ^ u64::from(a ^ b ^ c ^ valid);
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    eprintln!(
        "K epoch {} Rust counters {}",
        size_of::<k::RcDeviceEpoch>(),
        size_of::<[u32; 3]>()
    );
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
