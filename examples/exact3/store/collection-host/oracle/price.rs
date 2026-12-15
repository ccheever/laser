use exact_collection_host::queue::price;
#[cfg(bench_run)]
use std::{hint::black_box, time::Instant};

#[cfg(bench_run)]
include!(env!("BINDINGS"));

fn rust(pairs: &[u64]) -> (u32, [u64; 2]) {
    match price(
        pairs
            .chunks_exact(2)
            .map(|p| (p[0] as usize, p[1] as usize)),
    ) {
        Ok(p) => (0, [p.packet as u64, p.record as u64]),
        Err(o) => (1, [o.actual as u64, o.limit as u64]),
    }
}

#[cfg(not(bench_run))]
fn main() {
    // tests/queue.rs cap_prices_distinct_log_entries_before_commit
    let cap = 1 << 20;
    let mut cases = vec![
        vec![10, cap - 48],
        vec![10, cap - 47],
        vec![],
        vec![0, 0],
        vec![1, 4083],
        vec![1, 4084],
        vec![u64::MAX, 1],
        vec![u64::MAX, 0],
        vec![u64::MAX - 37, 0],
        vec![u64::MAX - 38, 0],
        vec![u64::MAX - 11, 0],
        vec![u64::MAX - 12, 0],
        vec![0, 1 << 35],
    ];
    let mut seed = 0x56434u64;
    for n in 1..=16 {
        cases.push(
            (0..2 * n)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    seed >> 47
                })
                .collect(),
        );
    }
    for p in cases {
        let (tag, [a, b]) = rust(&p);
        println!(
            "{tag} {a} {b} {}",
            p.iter().map(u64::to_string).collect::<Vec<_>>().join(" ")
        );
    }
}

#[cfg(bench_run)]
fn main() {
    let inputs: Vec<u64> = (0..256).map(|i| (i * 37) % 513).collect();
    let run = |k: bool| {
        let start = Instant::now();
        let mut check = 0;
        for _ in 0..200000 {
            let p = black_box(inputs.as_slice());
            let (tag, [a, b]) = if k {
                let mut dst = [0; 2];
                (ch_price(p, &mut dst).unwrap(), dst)
            } else {
                rust(p)
            };
            check += black_box(a + b + tag as u64);
        }
        (start.elapsed().as_nanos(), check)
    };
    println!("price128 rust_ns k_ns checksum");
    for i in 0..8 {
        let mut times = [0; 2];
        let mut sums = [0; 2];
        for k in [i % 2, 1 - i % 2] {
            (times[k], sums[k]) = run(k == 1);
        }
        assert_eq!(sums[0], sums[1]);
        println!("{} {} {} {}", i, times[0], times[1], sums[0]);
        if i == 7 {
            for line in std::fs::read_to_string("/proc/self/status")
                .unwrap_or_default()
                .lines()
                .filter(|l| l.starts_with("VmHWM"))
            {
                println!("{line}");
            }
        }
    }
}
