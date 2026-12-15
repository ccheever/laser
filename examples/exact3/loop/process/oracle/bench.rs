use std::hint::black_box;
use std::time::Instant;
include!("abi/process.rs");
include!("scrub.rs");

fn main() {
    let values: Vec<_> = include_str!("names").lines().collect();
    let mode = std::env::args().nth(1).unwrap();
    let start = Instant::now();
    let mut count = 0u64;
    for _ in 0..20000 {
        for &name in &values {
            let yes = if mode == "k" {
                ffi::lo_process_scrubbed(black_box(name.as_bytes())).unwrap()
            } else {
                scrubbed(black_box(name))
            };
            count += u64::from(black_box(yes));
        }
    }
    println!("{count} {}", start.elapsed().as_nanos());
}
