use std::{hint::black_box, time::Instant};

fn main() {
    let s=b"<?xml version='1.0'?>\n<!-- wordmark -->\n<!DOCTYPE svg><svg viewBox='0 0 300 150'><text>Hello</text></svg>";
    for pair in 0..8 {
        for k in [pair % 2 == 0, pair % 2 != 0] {
            let at = Instant::now();
            let mut n = 0;
            for _ in 0..100000 {
                n += if k {
                    ffi::svg_sniff(black_box(s)).unwrap()
                } else {
                    sniff(black_box(s))
                } as u32;
            }
            let ns = at.elapsed().as_nanos();
            assert_eq!(n, 100000);
            println!("{pair} {} {ns}", if k { "K" } else { "Rust" });
        }
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "{}",
        status
            .lines()
            .find(|line| line.starts_with("VmHWM"))
            .unwrap()
    );
}
