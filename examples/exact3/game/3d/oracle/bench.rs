#![allow(dead_code, unused_imports, unused_macros)]
use std::hint::black_box;
use std::time::Instant;
mod text;

// Both sides accept bytes, validate UTF-8 and borrow one reusable output.
// The third sample measures the original Rust entry on already valid text.
#[inline(never)]
fn process(path: u32, input: &str, dst: &mut [u8]) -> usize {
    match path {
        0 => text::keep(std::str::from_utf8(black_box(input.as_bytes())).unwrap(), dst),
        1 => k::g3_keep(input.as_bytes(), dst).unwrap() as usize,
        _ => text::keep(input, dst),
    }
}

fn sample(path: u32, input: &str, dst: &mut [u8], expected: &[u8]) -> u128 {
    let start = Instant::now();
    for _ in 0..256 {
        let n = process(path, black_box(input), black_box(dst));
        assert_eq!(n, expected.len());
        black_box(&dst[..n]);
    }
    let ns = start.elapsed().as_nanos();
    assert_eq!(&dst[..expected.len()], expected);
    ns
}
fn main() {
    let src = include_str!("lit.wgsl");
    let mut dst = vec![0; src.len() + 1];
    let len = process(2, src, &mut dst);
    let expected = dst[..len].to_vec();
    if let Some(p) = std::env::args().nth(1) {
        dst.fill(0);
        sample(p.parse().unwrap(), src, &mut dst, &expected);
        return;
    }
    println!(
        "input_bytes={},output_bytes={},buffer_bytes={},iterations=256",
        src.len(),
        len,
        dst.len()
    );
    println!("pair,rust_ns,k_ns,typed_rust_ns,rust_repeat_ns");
    for i in 0..13 {
        let order = if i % 2 == 0 {
            [0, 1, 2, 3]
        } else {
            [3, 2, 1, 0]
        };
        let mut times = [0; 4];
        for path in order {
            dst.fill(0);
            times[path] = sample([0, 1, 2, 0][path], src, &mut dst, &expected);
        }
        if i > 1 {
            println!(
                "{},{},{},{},{}",
                i - 1,
                times[0],
                times[1],
                times[2],
                times[3]
            );
        }
    }
}
