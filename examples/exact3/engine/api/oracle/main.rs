mod replies;
mod viewport;
use exact_engine_api::*;
mod k {
    include!(env!("BINDINGS"));
}

fn random(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}

fn main() {
    if replies::child() {return}
    replies::check();
    let mut seed = 0x7ec3;
    let edges = [0, 1, 1 << 63, u64::MAX, f64::MAX.to_bits(), f64::INFINITY.to_bits(),
                 f64::NEG_INFINITY.to_bits(), f64::NAN.to_bits(), (-1f64).to_bits()];
    for bits in edges.into_iter().chain((0..10000).map(|_| random(&mut seed))) {
        let expected = Arrival::try_from(f64::from_bits(bits)).map_or(0, |a| !a.ms().to_bits());
        assert_eq!(k::ea_checked_reading(bits).unwrap(), expected, "{bits:x}");
    }
    println!("10009 arrivals matched");
    viewport::check(&mut seed);
}
