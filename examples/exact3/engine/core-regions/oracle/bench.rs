use exact_core_regions::template::{address, occurrences};
use std::{hint::black_box, time::Instant};
include!(env!("REGIONS_BINDING"));
#[link(name = "regions", kind = "static")]
unsafe extern "C" {}

fn sample(mode: usize) -> (u128, usize) {
    let now = Instant::now();
    let mut sum = 0;
    for _ in 0..100_000 {
        let p = black_box("/0:3:n:7/1");
        let k = black_box("s:a key of more than nine bytes");
        let s = if mode == 3 {
            let mut dst = vec![0; p.len() + k.len() + 6];
            let len = ffi::cr_address(p.as_bytes(), k.as_bytes(), &mut dst).unwrap();
            assert!(len <= dst.len() as u64);
            dst.truncate(len as usize);
            String::from_utf8(dst).unwrap()
        } else {
            if mode == 2 {
                std::str::from_utf8(black_box(p.as_bytes())).unwrap();
                std::str::from_utf8(black_box(k.as_bytes())).unwrap();
            }
            address(p, k)
        };
        if mode == 3 {
            let mut cursor = 0;
            loop {
                let span = ffi::cr_next(s.as_bytes(), cursor).unwrap();
                if span == 0 {
                    break;
                }
                cursor = u32::try_from(span & 0xffff_ffff).unwrap();
                sum += black_box(&s[(span >> 32) as usize..cursor as usize]).len()
            }
        } else {
            if mode == 2 {
                std::str::from_utf8(black_box(s.as_bytes())).unwrap();
            }
            for item in occurrences(&s) {
                sum += black_box(item).len()
            }
        }
        sum += black_box(s.capacity());
    }
    (now.elapsed().as_nanos(), sum)
}
mod scaling { include!("harvest/scaling.rs"); }
fn main() {
    println!("round,rust_ns,noise_ns,checked_ns,k_ns,sum");
    for i in 0..17 {
        let mut row = [0; 4];
        let mut sums = [0; 4];
        for j in 0..4 {
            let m = if i % 2 == 0 { j } else { 3 - j };
            (row[m], sums[m]) = sample(m);
        }
        assert!(sums.iter().all(|x| *x == sums[0]));
        if i >= 2 {
            println!(
                "{},{},{},{},{},{}",
                i - 1,
                row[0],
                row[1],
                row[2],
                row[3],
                sums[0]
            )
        }
    }
    scaling::run(true);
}
