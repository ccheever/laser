use exact_web_bake::Refusal;
use std::{hint::black_box, time::Instant};
include!("abi/wb.rs");

fn main() {
    let value = Refusal::new(
        "web.rust-bake-dispatch",
        "No checked query arm serves this source",
    )
    .at("countOtherLetters");
    let mut rust = Vec::with_capacity(256);
    let mut k = vec![0u8; rust.capacity()];
    let mut len = 0;
    for pair in 0..12 {
        let mut samples = [0; 2];
        for j in 0..2 {
            let side = (pair + j) % 2;
            let start = Instant::now();
            if side == 0 {
                for _ in 0..100000 {
                    rust.clear();
                    serde_json::to_writer(&mut rust, black_box(&value)).unwrap();
                    black_box(&rust);
                }
            } else {
                for _ in 0..100000 {
                    let v = black_box(&value);
                    len = wb_refusal(
                        v.id.as_bytes(),
                        v.detail.as_bytes(),
                        v.source.as_ref().unwrap().as_bytes(),
                        true,
                        0,
                        &mut k,
                    )
                    .unwrap() as usize;
                    black_box(&k[..len]);
                }
            }
            samples[side] = start.elapsed().as_nanos();
        }
        assert_eq!(rust, k[..len]);
        println!(
            "{pair},{},{},{},{},{}",
            samples[0],
            samples[1],
            len,
            rust.capacity(),
            k.capacity()
        );
    }
}
