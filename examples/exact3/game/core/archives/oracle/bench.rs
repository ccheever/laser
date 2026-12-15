use exact_game_core::{Identity, LoadError, Sim};
use exact_game_drift::Drift;
use std::hint::black_box;
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}
mod data {
    pub use exact_game_core::data::DecodeError;
}
mod chance {
    pub use exact_game_core::CHANCE_ID;
}
mod compact {
    include!(concat!(env!("AR_DIR"), "/oracle/adapter/compact.rs"));
}
fn main() {
    let mut sim = Sim::new::<Drift>(Default::default(), 42, Identity::default()).unwrap();
    sim.step(10);
    let s = sim.freeze();
    let input = s.uncompressed_bytes();
    let expected = exact_game_core::compact_save(input).unwrap();
    assert_eq!(compact::compact_save(input).unwrap(), expected);
    let sample = |k: bool| {
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let b = black_box(input);
            let result = if k {
                compact::compact_save(b)
            } else {
                exact_game_core::compact_save(b)
            };
            drop(black_box(result.unwrap()));
        }
        start.elapsed().as_nanos()
    };
    println!("drift_tick10_bytes,compact_bytes,calls,rust_ns,k_ns");
    for i in 0..9 {
        let a = sample(i % 2 == 1);
        let b = sample(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{},{},1000,{r},{k}", input.len(), expected.len());
    }
}
