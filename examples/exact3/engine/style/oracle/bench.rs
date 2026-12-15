include!(concat!(env!("K_ABI"), "/style.rs"));
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> (u128, u64) {
    let words = ["opacity", "text_color", "width", "row_gap", "translate_z"];
    let mut sum = 0;
    let start = Instant::now();
    for i in 0..50000 {
        let s = black_box(words[i % words.len()]);
        sum += if k {
            ffi::es_property(s.as_bytes(), &mut [0; 3]).unwrap() as u64
        } else {
            exact_style::style_property(s).unwrap() as u64
        };
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    println!("style_property 50000 hits, Rust ns, K ns, checksum");
    for i in 0..9 {
        let (r, k) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        assert_eq!(r.1, k.1);
        println!("{} {} {}", r.0, k.0, r.1);
    }
}
