use std::{hint::black_box, path::PathBuf, time::Instant};
include!("minimal.rs");
include!("abi/core.rs");

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let plans: Vec<_> = (0..21)
        .map(|n| {
            let bits = (1 << n) >> 1;
            (bits, plan(bits, "rust", "session"))
        })
        .collect();
    let mut count = 0;
    let start = Instant::now();
    for _ in 0..100000 {
        for (bits, p) in black_box(&plans) {
            let yes = if k {
                at_core_no_std(*bits, p.catalogue.as_bytes(), p.piece.as_bytes()).unwrap()
            } else {
                p.uses_no_std()
            };
            count += black_box(yes) as u64;
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), count);
}
