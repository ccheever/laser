include!("abi/component.rs");
use std::{hint::black_box, time::Instant};

fn measure(check: fn(u64, u64) -> bool, sizes: &[(u64, u64)]) -> (u128, usize) {
    let start = Instant::now();
    let mut passed = 0;
    for _ in 0..500_000 {
        for &(a, b) in black_box(sizes) {
            passed += black_box(check(a, b)) as usize;
        }
    }
    (start.elapsed().as_nanos(), passed)
}

fn main() {
    let sizes: Vec<_> = include_str!("growth.tsv")
        .lines()
        .take(2)
        .map(|line| {
            let mut row = line.split('\t').skip(1);
            (
                row.next().unwrap().parse().unwrap(),
                row.next().unwrap().parse().unwrap(),
            )
        })
        .collect();
    let rust = |a: u64, b: u64| b.saturating_sub(a) <= 350 * 64;
    let k = |a, b| cli_component_growth(a, b).unwrap();
    println!("growth_50_400 round rust_ns k_ns accepted");
    for n in 0..10 {
        let (r, l) = if n % 2 == 0 {
            (measure(rust, &sizes), measure(k, &sizes))
        } else {
            let l = measure(k, &sizes);
            (measure(rust, &sizes), l)
        };
        assert_eq!(r.1, l.1);
        println!("{n} {} {} {}", r.0, l.0, r.1);
    }
}
