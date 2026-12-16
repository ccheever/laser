#![allow(dead_code, unused_imports, unused_variables, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
use std::{hint::black_box, time::Instant};
#[inline(never)]
fn flat(mut w: u32, mut h: u32, level: u32, format: Format, out: &mut [u32]) -> u64 {
    if level > 32 || out.len() < 2 {
        return u64::MAX;
    }
    let mut bytes = 0;
    for _ in 0..level {
        bytes += format.row_bytes(w) as u64 * format.block_rows(h) as u64;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    out[0] = w;
    out[1] = h;
    bytes
}
fn run(arm: usize) -> (u128, u64) {
    let arrays = [
        Format::Rgba8Unorm,
        Format::R8Unorm,
        Format::Astc4x4Unorm,
        Format::Astc8x8Unorm,
    ]
    .map(|format| Array {
        binding: 1,
        name: "a",
        size: [1024, 512],
        layers: 2,
        format,
        levels: 11,
        length: |_| 0,
    });
    let mut dst = [0; 2];
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 0..262144 {
        let a = black_box(&arrays[i % 4]);
        let l = black_box((i % 11) as u32);
        let n = match arm {
            0 => {
                let (s, n) = a.mip(l);
                dst = s;
                n as u64
            }
            1 => k::rc_mip_offset(a.size[0], a.size[1], l, a.format as u32, &mut dst).unwrap(),
            _ => flat(a.size[0], a.size[1], l, a.format, &mut dst),
        };
        digest = digest
            .wrapping_mul(31)
            .wrapping_add(n + dst[0] as u64 + ((dst[1] as u64) << 32));
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        let (_, digest) = run(arm.parse().unwrap());
        println!("{digest}");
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
