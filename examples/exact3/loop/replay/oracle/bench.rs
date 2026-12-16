use std::hint::black_box;
use std::time::Instant;
mod abi { include!("abi/replay.rs"); }
include!("resolve.rs");

fn pair(name: &str, n: usize, mut rust: impl FnMut() -> u64, mut k: impl FnMut() -> u64) {
    assert_eq!(rust(), k());
    let time = |f: &mut dyn FnMut() -> u64| {
        let start = Instant::now();
        for _ in 0..n { black_box(f()); }
        start.elapsed().as_nanos()
    };
    for i in 0..11 {
        let (r, l) = if i % 2 == 0 {
            (time(&mut rust), time(&mut k))
        } else {
            let t = time(&mut k);
            (time(&mut rust), t)
        };
        println!("{name},{i},{n},{r},{l},{}", time(&mut rust));
    }
}

fn main() {
    println!("workload,pair,calls,rust_ns,k_ns,control_ns");
    let loc = Locations(["old","new"]);
    pair("location",100000,|| {
        let row = black_box([None,Some(1u64)]);
        let got = loc.resolve(row,black_box(true)).unwrap().unwrap();
        black_box(got).1 + 1
    },|| abi::lo_replay_resolve(black_box(false), black_box(true), black_box(true)).unwrap() as u64);
}
