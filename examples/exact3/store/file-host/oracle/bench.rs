#![allow(dead_code)]
use exact_store_api::{Durability, Refusal};
use exact_store_web::Options;
use fh_k::{FhBounds, FhRequest};
use std::{hint::black_box, time::Instant};

mod pool {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/pool.rs"));
}
mod debt {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/debt.rs"));
}

struct Work {
    request: FhRequest,
    bounds: FhBounds,
    mode: u32,
}

fn stock(w: &Work) -> u32 {
    let r = debt::Request {
        bytes: w.request.bytes,
        entries: w.request.entries,
    };
    let b = w.bounds;
    let options = Options {
        replay_bytes: b.replay,
        replay_entries: b.max_entries,
        backpressure_bytes: b.pressure,
        ..Options::default()
    };
    let mode = if w.mode == 0 {
        Durability::Strict
    } else {
        Durability::Relaxed
    };
    match r.admit((b.records, b.entries, b.extent), &options, mode) {
        Ok(()) => 0,
        Err(Refusal::BatchOutOfBounds) => 3,
        Err(Refusal::Busy) => 5,
        _ => unreachable!(),
    }
}

fn laser(w: &Work) -> u32 {
    fh_k::fh_admit(w.request, &w.bounds, w.mode).unwrap()
}

fn sample(cases: &[Work], f: impl Fn(&Work) -> u32, reference: u64) -> u128 {
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..1024 {
        for w in cases {
            sum += black_box(f(black_box(w))) as u64;
        }
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(sum, reference * 1024);
    elapsed
}

fn main() {
    let mut sum = 0;
    let mut cases = vec![];
    for row in include_str!("admit.txt").lines() {
        let v: Vec<u64> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
        let w = Work {
            request: FhRequest {
                bytes: v[0],
                entries: v[1],
            },
            bounds: FhBounds {
                records: v[2],
                entries: v[3],
                extent: v[4],
                replay: v[5],
                max_entries: v[6],
                pressure: v[7],
            },
            mode: v[8] as u32,
        };
        assert_eq!(stock(&w) as u64, v[9]);
        assert_eq!(laser(&w) as u64, v[9]);
        sum += v[9];
        cases.push(w);
    }
    assert!(!cases.is_empty());
    let r = || sample(&cases, stock, sum);
    let k = || sample(&cases, laser, sum);
    match std::env::args().nth(1).as_deref() {
        Some("rust") => {
            r();
            return;
        }
        Some("k") => {
            k();
            return;
        }
        _ => {}
    }
    r();
    k();
    println!("round,calls,rust_ns,k_ns,rust_repeat_ns");
    for i in 0..11 {
        let (a, b) = if i % 2 == 0 {
            (r(), k())
        } else {
            let b = k();
            (r(), b)
        };
        println!("{i},{},{a},{b},{}", cases.len() * 1024, r());
    }
}
