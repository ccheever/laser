use exact_plan::Stdlib;

#[cfg(not(bench_roster))]
fn main() {
    for f in Stdlib::ALL {
        println!("{}\t{f:?}\t{}\t{}", f as u8, calls::check(f) as u32, calls::can_refuse(f) as u8);
    }
}

#[cfg(bench_roster)]
mod k {
    include!(env!("BINDINGS"));
}

#[cfg(bench_roster)]
fn main() {
    use std::{hint::black_box, time::Instant};
    let timed = |native: bool| {
        let mut sum = 0u32;
        let start = Instant::now();
        for _ in 0..100000 {
            for f in black_box(&Stdlib::ALL) {
                sum += if native {
                    k::web_call_check(*f as u8).unwrap()
                } else {
                    calls::check(*f) as u32
                };
            }
        }
        (start.elapsed().as_nanos(), black_box(sum))
    };
    println!("round,rust_ns,k_ns,checksum");
    for i in 0..12 {
        let first = timed(i%2 == 0);
        let second = timed(i%2 != 0);
        assert_eq!(first.1, second.1);
        let (r,k) = if i%2 == 0 {(second,first)} else {(first,second)};
        if i>0 { println!("{i},{},{},{}",r.0,k.0,k.1); }
    }
}
