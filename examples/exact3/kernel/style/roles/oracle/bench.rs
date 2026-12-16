use exact_kernel_style::style::roles;
use std::{hint::black_box, time::Instant};

const CASES: [&str; 8] = [
    "Canvas", "-exact-secondary-label", "var(--exact-accent, LinkText)",
    "var(--exact-accent-text, AccentColorText)", "secondary-label", "",
    "-apple-system-label", "var(--exact-label, red)",
];

fn batch(n: usize) -> u64 {
    let mut sum = 0;
    for _ in 0..n {
        for name in CASES {
            sum += u64::from(black_box(roles::role(black_box(name))).unwrap_or(255));
        }
    }
    sum
}
fn main() {
    for name in CASES {
        println!("{:?}", roles::role(name));
    }
    black_box(batch(1000));
    let start = Instant::now();
    let check = batch(10000);
    println!("{} {check}", start.elapsed().as_nanos());
}
