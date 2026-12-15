use std::{hint::black_box, time::Instant};
include!(concat!(env!("TMPDIR"), "/native/fx.rs"));
fn main() {
    println!("division_200000,order,rust_ns,k_ns,checksum");
    for i in 0..10 {
        let mut ns = [0; 2];
        let mut sums = [0u32; 2];
        for id in [i % 2, 1 - i % 2] {
            let time = Instant::now();
            let mut checksum = 0u32;
            for x in 0..200000u32 {
                let (hi, lo, p, q) = black_box((x * 31, x * 47, 1 + x % 921600, x & 1 == 0));
                checksum ^= black_box(if id == 0 {
                    exact_game_fx::definition::fx_div(hi, lo, x & 255, p, q)
                } else {
                    ffi::fx_div(hi, lo, x & 255, p, q).unwrap()
                });
            }
            sums[id] = checksum;
            ns[id] = time.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!("{i},{},{},{},{}", i % 2, ns[0], ns[1], sums[0]);
    }
}
