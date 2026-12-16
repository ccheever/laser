include!(concat!(env!("W"), "/abi/post.rs"));
use exact_game_post::ToneCurve;
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> (u128, u32) {
    let t = Instant::now();
    let mut sum = 0u32;
    for i in 0..1_000_000 {
        let x = black_box((i % 4096) as f32 / 512.);
        let y = if k { ffi::gp_tone(2,x).unwrap() } else { ToneCurve::Filmic.map(x) };
        sum = sum.wrapping_add(black_box(y).to_bits());
    }
    (t.elapsed().as_nanos(),sum)
}
fn main() {
    println!("filmic_1m rust_ns k_ns checksum");
    for n in 0..10 {
        let (a,b) = if n%2==0 {(sample(false),sample(true))} else {
            let k=sample(true);
            (sample(false),k)
        };
        assert_eq!(a.1,b.1);
        println!("{} {} {}",a.0,b.0,a.1);
    }
}
