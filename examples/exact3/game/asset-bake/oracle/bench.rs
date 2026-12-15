include!(concat!(env!("S"), "/abi/bake.rs"));
use exact_game_asset_bake::inflate::adler32;
use std::{hint::black_box, time::Instant};

fn measure(data: &[u8], f: fn(&[u8]) -> u32, expected: u32) -> u128 {
    let t = Instant::now();
    for _ in 0..128 {
        assert_eq!(black_box(f(black_box(data))), expected);
    }
    t.elapsed().as_nanos()
}

fn main() {
    let data: Vec<_> = (0..65536).map(|i| (i * 137) as u8).collect();
    let expected = adler32(&data);
    let rust = || measure(&data, adler32, expected);
    let k = || measure(&data, |s| ab_adler32(s).unwrap(), expected);
    let _ = (rust(), k());
    println!("adler32 128 x 65536 bytes, rust_ns k_ns control_rust_ns");
    for i in 0..9 {
        let (a,b) = if i % 2 == 0 { (rust(), k()) } else { let b = k(); (rust(), b) };
        println!("{a} {b} {}",rust());
    }
}
