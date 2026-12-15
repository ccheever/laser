use exact_game_asset::model_picture::Encoding;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("S"), "/abi/asset.rs"));
fn sample(k: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0;
    for i in 0..200000 {
        let enc = black_box(Encoding::PRIORITY[i % 4]);
        let side = black_box(256 << (i % 3));
        sum += if k {
            ga_chain_bytes(enc as u32, side).unwrap()
        } else {
            enc.chain_bytes(side) as u64
        };
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    println!("pair,rust_ns,k_ns,checksum");
    for pair in 0..12 {
        let mut a = sample(pair % 2 != 0);
        let mut b = sample(pair % 2 == 0);
        if pair % 2 != 0 {
            std::mem::swap(&mut a, &mut b);
        }
        assert_eq!(a.1, b.1);
        if pair != 0 {
            println!("{pair},{},{},{}", a.0, b.0, a.1);
        }
    }
    extern "C" { fn process_peak_kib() -> u64; }
    // The C helper has no parameters or borrowed data.
    let kib = unsafe { process_peak_kib() };
    assert_ne!(kib, 0);
    eprintln!("VmHWM: {kib} KiB");
}
