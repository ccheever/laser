use std::hint::black_box;
use std::time::Instant;
include!("devices.rs");
include!("reference_pid.rs");

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let inputs: &[&str] = &include!("corpus.rs");
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..10_000 {
        for s in inputs {
            let text = black_box(*s);
            let pid = if mode == "rust" {
                parse_launch_pid(text).unwrap_or(0)
            } else {
                at_parse_launch_pid(text.as_bytes()).unwrap()
            };
            sum = sum.wrapping_add(u64::from(black_box(pid)));
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), sum);
}
