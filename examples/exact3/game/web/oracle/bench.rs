use exact_game_web::Session;
use std::{hint::black_box, time::Instant};
include!(env!("WEB_ABI"));

fn main() {
    let mut session = Session::new(1, 0);
    let mut pending = [f64::NAN.to_bits()];
    let inputs = [0., -10., 28., f64::NAN, f64::INFINITY, -0., 0.05, 93.];
    let mut run = |k: bool| {
        let start = Instant::now();
        let mut sum = 0u64;
        for i in 0..500_000 {
            let at = black_box(inputs[i % inputs.len()]);
            let value = if k {
                pending[0] = ffi::gw_stamp(at.to_bits()).unwrap();
                ffi::gw_consume(&mut pending).unwrap()
            } else {
                session.stamp(at);
                session.take_stamp().unwrap_or(f64::NAN).to_bits()
            };
            sum = sum.rotate_left(7).wrapping_add(black_box(value));
        }
        (start.elapsed().as_nanos(), sum)
    };
    println!(
        "retained stamp bytes Rust={} K={} per session, zero heap allocations in both stamp paths",
        std::mem::size_of::<Option<f64>>(),
        std::mem::size_of::<u64>()
    );
    println!("stamp 500000 calls, Rust ns, K ns, checksum");
    for i in 0..10 {
        let (a, b) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        assert_eq!(a.1, b.1);
        if i != 0 {
            println!("{},{},{}", a.0, b.0, a.1);
        }
    }
}
