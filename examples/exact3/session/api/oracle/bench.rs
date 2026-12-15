use std::{hint::black_box, time::Instant};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}
fn sample(k_run: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0;
    for i in 0..100_000u64 {
        let turns = black_box(i);
        let digest = black_box(i.wrapping_mul(0x9e3779b97f4a7c15));
        let s = if k_run {
            let mut buf = vec![0; 37];
            let n = k::sa_checkpoint(turns, digest, &mut buf).unwrap();
            buf.truncate(n as usize);
            String::from_utf8(buf).unwrap()
        } else {
            exact_session_api::checkpoint(turns, digest)
        };
        sum += black_box(s).bytes().map(u64::from).sum::<u64>();
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    if let Some(side) = std::env::args().nth(1) {
        println!("{:?}", sample(side == "k"));
        return;
    }
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..9 {
        let (a, b) = (sample(i % 2 == 1), sample(i % 2 == 0));
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        println!("{i},{},{},{}", r.0, k.0, r.1);
    }
}
