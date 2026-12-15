use super::{api, ffi, rng};
use std::hint::black_box;
use std::time::Instant;

pub fn run() {
    let mut seed = 0x9e3779b97f4a7c15;
    let mut data = [0u8; 256];
    for c in &mut data {
        *c = b'a' + (rng(&mut seed) % 26) as u8;
    }
    let parts = [16, 240];
    let (a, b) = data.split_at(16);
    let text = [
        std::str::from_utf8(a).unwrap(),
        std::str::from_utf8(b).unwrap(),
    ];
    let rust = || api::digest_id(black_box(text)).unwrap() as u64;
    let k = || ffi::ca_digest_id(black_box(&data), black_box(&parts)).unwrap();
    let expected = rust();
    assert_eq!(expected, k());
    let time = |op: &dyn Fn() -> u64| {
        let start = Instant::now();
        for _ in 0..10000 {
            assert_eq!(op(), expected);
        }
        start.elapsed().as_nanos()
    };
    println!("SHA-256 ID, 16+240 ASCII bytes, 10000 calls, result {expected}");
    println!("rust_ns,k_ns");
    for i in 0..5 {
        let (r, t) = if i % 2 == 0 {
            (time(&rust), time(&k))
        } else {
            let t = time(&k);
            (time(&rust), t)
        };
        println!("{r},{t}");
    }
}
