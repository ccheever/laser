use std::hint::black_box;
use std::time::Instant;

#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/clocks.rs");
}

fn main() {
    fn sample(f: impl Fn(f64, u64) -> f64) -> (u128, u64) {
        let start = Instant::now();
        let mut sum = 0u64;
        for i in 1..=500_000 {
            sum = sum.wrapping_add(black_box(f(black_box(125.), black_box(i))).to_bits());
        }
        (start.elapsed().as_nanos(), sum)
    }
    for i in 0..10 {
        let rust = || sample(reference::virtual_frame);
        let laser = || sample(|base, k0| k::cp_clocks_virtual_frame(base, k0).unwrap());
        let (r, l) = if i % 2 == 0 {
            (rust(), laser())
        } else {
            let l = laser();
            (rust(), l)
        };
        assert_eq!(r.1, l.1);
        if i != 0 {
            println!("{} {} {}", r.0, l.0, l.1);
        }
    }
}
