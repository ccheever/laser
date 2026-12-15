use exact_game_core::data;
use std::{hint::black_box, time::Instant};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}
fn sample(bytes: &[u8], laser: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut total = 0u64;
    for _ in 0..20000 {
        let b = black_box(bytes);
        let value = if laser {
            k::gc_content_hash(b).unwrap()
        } else {
            let mut h = data::Hasher::new();
            h.bytes(b);
            h.finish()
        };
        total = total.wrapping_add(black_box(value));
    }
    (now.elapsed().as_nanos(), total)
}
fn main() {
    let bytes = data::encode(&vec![17u8; 1024]);
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..10 {
        let a = sample(&bytes, i % 2 == 0);
        let b = sample(&bytes, i % 2 != 0);
        assert_eq!(a.1, b.1);
        let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        if i > 0 {
            println!("{i},{},{},{}", r.0, k.0, r.1);
        }
    }
}
