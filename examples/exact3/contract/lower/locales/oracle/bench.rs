#![allow(dead_code)]
mod error;
use error::{LowerError, err};
mod intersect;
use std::{hint::black_box, time::Instant};
fn main() {
    let batch = [
        "1e2", "-4.9e+2", "", ".", "x", "09", "9.42", "0.", ".1", "1E", "1.1.1", "-3e-0",
    ];
    let mut expected = None;
    for pair in 0..8 {
        for k in [pair % 2 == 0, pair % 2 != 0] {
            let start = Instant::now();
            let mut n = 0u32;
            for _ in 0..20000 {
                for s in black_box(&batch) {
                    let s = black_box(*s);
                    let ok = if k {
                        cl_ffi::cl_intersect_css_number(s.as_bytes()).unwrap()
                    } else {
                        intersect::css_number(s)
                    };
                    n += ok as u32;
                }
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(n, *expected.get_or_insert(n));
            println!(
                "css_number,{pair},{},{ns},{n}",
                if k { "K" } else { "Rust" }
            );
        }
    }
}
