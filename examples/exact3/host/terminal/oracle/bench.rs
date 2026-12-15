use std::hint::black_box;
use std::time::Instant;
use exact_terminal::raster::sextant_char;
include!(env!("TERM_BINDINGS"));

fn sample(f: impl Fn(u8) -> u32) -> (u128, u64) {
    let mut sum = 0u64;
    let start = Instant::now();
    for i in 0..1_048_576 {
        sum += u64::from(f(black_box(i as u8)));
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    println!("round,rust_ns,k_ns,rust_control_ns,checksum");
    let rust = || sample(|x| sextant_char(x) as u32);
    let k = || sample(|x| term_raster_sextant_char(x.into()).unwrap());
    for i in 0..12 {
        let (a,b) = if i % 2 == 0 {
            (rust(), k())
        } else {
            let b = k();
            (rust(), b)
        };
        let c = rust();
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        if i > 0 {
            println!("{i},{},{},{},{}", a.0,b.0,c.0,a.1);
        }
    }
}
