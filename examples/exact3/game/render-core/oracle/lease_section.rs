// Isolate the metadata loan, independently of free-run search, users,
// owner checking and writing the bytes to the mirror.
#![allow(dead_code)]
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
fn run<const ARM: usize>() -> (u128, u64) {
    let mut rows = [k::RcPayloadLease::default(); 256];
    let mut tuples = [(0u32, 0u32); 256];
    let mut digest = 0u64;
    let start = Instant::now();
    for i in 0..131072u32 {
        let index = black_box((i * 37) & 255);
        let count = black_box((i & 3) + 1);
        let item = if ARM == 0 {
            let row = &mut tuples[index as usize];
            row.1 = count;
            let generation = row.0;
            black_box(&*row);
            row.0 = row.0.checked_add(1).unwrap();
            row.1 = 0;
            generation
        } else {
            let row = &mut rows[index as usize];
            if ARM == 1 {
                let generation = k::rc_payload_issue(row, count).unwrap();
                black_box(&*row);
                let next = k::rc_next_generation(row.generation).unwrap();
                assert!(k::rc_payload_retire(row, next).unwrap());
                generation
            } else {
                assert!(count > 0);
                row.length = count;
                let generation = row.generation;
                black_box(&*row);
                row.generation = row.generation.checked_add(1).unwrap();
                row.length = 0;
                generation
            }
        };
        digest = digest.wrapping_mul(1099511628211) ^ u64::from(item);
    }
    let elapsed = start.elapsed().as_nanos();
    if ARM == 0 {
        assert!(tuples.iter().all(|r| *r == (512, 0)))
    } else {
        assert!(rows.iter().all(|r| r.generation == 512 && r.length == 0))
    }
    (elapsed, digest)
}
fn main() {
    eprintln!(
        "K lease {} Rust pair {}",
        size_of::<k::RcPayloadLease>(),
        size_of::<(u32, u32)>()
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
