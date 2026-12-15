mod k {
    include!(env!("APP_BINDINGS"));
}
use std::{hint::black_box, time::Instant};
fn main() {
    let arg = "Alpha aAa αβ".repeat(16);
    let rust = || u32::try_from(llp_terminal::corpus::count_ci(black_box(&arg), "aa")).unwrap();
    let laser = || k::llp_count(black_box(arg.as_bytes()), b"aa").unwrap();
    assert_eq!(rust(), laser());
    for i in 0..10 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let arm = (i + j) % 2;
            let t = Instant::now();
            if arm == 0 {
                for _ in 0..10000 {
                    black_box(rust());
                }
            } else {
                for _ in 0..10000 {
                    black_box(laser());
                }
            }
            pair[arm] = t.elapsed().as_nanos();
        }
        println!("{i},{},{}", pair[0], pair[1]);
    }
}
