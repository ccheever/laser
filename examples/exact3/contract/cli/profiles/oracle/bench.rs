use contract::CompileError;
use exact_kernel_style::StyleId;
use std::{hint::black_box, time::Instant};
#[path = "abi/profiles.rs"]
mod k;
#[path = "terminal.rs"]
mod stock;

fn batch(f: impl Fn(StyleId) -> u32) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..4096 {
        for row in StyleId::ALL {
            sum += black_box(f(black_box(row))) as u64;
        }
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let rust = |row| stock::admission(row).map_or(u32::MAX, |v| v as u32);
    let laser = |row: StyleId| k::cli_admission(row.bit()).unwrap();
    for row in StyleId::ALL {
        assert_eq!(rust(row), laser(row));
    }
    println!(
        "warm-terminal {} lookups, Rust_ns K_ns",
        StyleId::COUNT * 4096
    );
    for i in 0..7 {
        let (a, b);
        if i % 2 == 0 {
            a = batch(rust);
            b = batch(laser);
        } else {
            b = batch(laser);
            a = batch(rust);
        }
        assert_eq!(a.1, b.1);
        println!("{} {} {}", a.0, b.0, a.1);
    }
}
