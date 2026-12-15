#![allow(dead_code)]
use exact_apple_tool::{build, Result};
use std::{hint::black_box, time::Instant};
mod ledger;
include!("abi/symbols.rs");

fn main() {
    let corpus: Vec<_> = include_str!("names.tsv")
        .lines()
        .map(|s| {
            let (expected, text) = s.split_once('\t').unwrap();
            (expected.parse::<u64>().unwrap(), text)
        })
        .collect();
    let rounds = 20000;
    let k = std::env::args().nth(1).unwrap() == "k";
    let start = Instant::now();
    for _ in 0..rounds {
        for &(expected, text) in &corpus {
            let s = black_box(text);
            let got = if k {
                ffi::at_ledger_rust_crate(s.as_bytes()).unwrap()
            } else {
                ledger::rust_crate(s).map_or(0, |name| {
                    ((name.as_ptr() as u64 - s.as_ptr() as u64) << 32) | name.len() as u64
                })
            };
            assert_eq!(got, expected);
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), corpus.len() * rounds);
}
