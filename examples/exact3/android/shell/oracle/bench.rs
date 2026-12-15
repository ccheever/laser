use exact_android_shell::LaunchClock;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("ASH_ABI"), "/shell.rs"));

fn sample(mut wall: impl FnMut(u64) -> u64) -> (u128, u64) {
    let now = Instant::now();
    let mut check = 0u64;
    for t in 0..1_000_000u64 {
        check = check.wrapping_add(black_box(wall(black_box(t))));
    }
    (now.elapsed().as_nanos(), check)
}

fn main() {
    let real = black_box(1_750_000_000_000_000_000);
    let boot = black_box(46_000_000);
    let clock = LaunchClock::start(|| (real, boot));
    let offset = ash_clock(real, boot).unwrap();
    let sign = ash_negative(real, boot).unwrap();
    println!("launch wall_at, 1000000 timestamps per sample, no heap in either loop");
    println!(
        "Rust clock bytes {}, K carrier bytes {}",
        std::mem::size_of_val(&clock),
        std::mem::size_of_val(&(offset, sign))
    );
    let rust = || sample(|t| clock.wall_at(t));
    let k = || sample(|t| ash_wall(offset, t).unwrap());
    println!("rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (rust(), k())
        } else {
            let b = k();
            (rust(), b)
        };
        let c = rust();
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        println!("{},{},{},{}", a.0, b.0, c.0, a.1);
    }
}
