#![allow(dead_code)]
mod alignment {
    include!(concat!(env!("RUST_TREE"), "/layout/flex/src/alignment.rs"));
}
mod bench_round;
mod bench_targets;
mod compact;
mod packing;
mod geometry {
    pub type U = exact_layout_unit::LayoutUnit;
    pub const ZERO: U = U::ZERO;
}
mod stock {
    include!(concat!(env!("TMPDIR"), "/stock.rs"));
}
mod k {
    include!(concat!(env!("TMPDIR"), "/flex.rs"));
}
use std::hint::black_box;
use std::time::Instant;

mod quotient;
use quotient::{matched, matched_before};

fn prefix(arm: usize, rows: &[[u64; 6]]) -> u64 {
    let mut sum = 0u64;
    for _ in 0..256 {
        for &[_, free, index, count, rev, _] in black_box(rows) {
            let (f, i, n, r) = (free as i64, index as u32, count as u32, rev != 0);
            let v = match arm {
                0 | 1 => alignment::share_prefix(f, i as usize, n as usize, r),
                2 => matched(f, i, n, r),
                _ => k::fx_share_prefix(f, i, n, r).unwrap(),
            };
            sum = sum.wrapping_add(black_box(v as u64));
        }
    }
    sum
}

fn offsets(arm: usize, rows: &[[u64; 6]]) -> u64 {
    let mut sum = 0u64;
    for _ in 0..64 {
        for &[_, f, i, n, p, _] in black_box(rows) {
            let (f, i, n) = (f as i64, i as u32, n as u32);
            let v = match arm {
                0 | 1 => packing::packing(p).before(i as usize, n as usize, f),
                2 => matched_before(p as u32, i, n, f),
                _ => k::fx_before(p as u32, i, n, f).unwrap(),
            };
            sum = sum.wrapping_add(black_box(v as u64));
        }
    }
    sum
}

fn paired(name: &str, work: impl Fn(usize) -> u64) {
    let arms = ["rust", "control", "matched", "k"];
    let expected = work(0);
    for i in 0..24 {
        let mut times = [0u128; 4];
        for j in 0..4 {
            let arm = (i + j) % 4;
            let start = Instant::now();
            let value = work(arm);
            times[arm] = start.elapsed().as_nanos();
            assert_eq!(value, expected, "{}", arms[arm]);
        }
        if i >= 4 {
            println!(
                "{name},{},{},{},{},{},{}",
                i - 4,
                times[0],
                times[1],
                times[2],
                times[3],
                expected
            );
        }
    }
}

fn main() {
    let all: Vec<[u64; 6]> = std::fs::read("axes.bin")
        .unwrap()
        .chunks_exact(48)
        .map(|bytes| {
            std::array::from_fn(|i| u64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap()))
        })
        .collect();
    let rows: Vec<_> = all.iter().copied().filter(|r| r[0] == 0).collect();
    assert!(!rows.is_empty());
    for &[_, f, i, n, r, answer] in &rows {
        assert_eq!(matched(f as i64, i as u32, n as u32, r != 0) as u64, answer);
    }
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns,checksum");
    paired("prefix", |a| prefix(a, &rows));
    let before: Vec<_> = all.into_iter().filter(|r| r[0] == 4).collect();
    for &[_, f, i, n, p, answer] in &before {
        assert_eq!(
            matched_before(p as u32, i as u32, n as u32, f as i64) as u64,
            answer
        );
    }
    paired("before", |a| offsets(a, &before));
    bench_round::run();
    bench_targets::run();
}
