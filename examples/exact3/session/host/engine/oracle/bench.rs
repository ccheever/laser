use std::{hint::black_box, time::Instant};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}
fn sample(k_run: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0;
    use exact_session_host::{Answered, Verdict};
    for i in 0..1_000_000 {
        let v = black_box(Verdict::ALL[i % Verdict::ALL.len()]);
        let moved = black_box(i % 3 != 0);
        sum += if k_run {
            k::se_journal(13, v as u32, moved, true, true).unwrap()
        } else {
            Answered::Replied(v).admits_event() && moved
        } as u64;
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
