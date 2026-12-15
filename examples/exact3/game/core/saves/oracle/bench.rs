use exact_game_core::{Identity, Sim};
use exact_game_drift::{Args, Drift};
use std::hint::black_box;
use std::time::Instant;

mod k {
    include!(env!("SAVES_ABI"));
}

fn sample(k: bool, bytes: &[u8], expected: Identity) -> u128 {
    let start = Instant::now();
    for _ in 0..500_000 {
        let id = if k {
            let h = k::gc_saves_head(black_box(bytes)).unwrap();
            assert_eq!(h.code, 0);
            Identity {logic: h.logic, content: h.content}
        } else {
            Sim::identity_of(black_box(bytes)).unwrap()
        };
        assert_eq!(black_box(id), expected);
    }
    start.elapsed().as_nanos()
}

fn main() {
    let id = Identity {logic: 29, content: 46};
    let mut sim = Sim::new::<Drift>(Args::default(), 23, id).unwrap();
    sim.step(3);
    let bytes = sim.save();
    eprintln!("input_bytes={} result_bytes={} calls=500000", bytes.len(), std::mem::size_of::<k::GcSavesHead>());
    println!("round,rust_ns,k_ns,rust_control_ns");
    for i in 0..12 {
        let first = sample(i%2==1, &bytes, id);
        let second = sample(i%2==0, &bytes, id);
        let (r, k) = if i%2==0 {(first, second)} else {(second, first)};
        let control = sample(false, &bytes, id);
        if i!=0 { println!("{i},{r},{k},{control}"); }
    }
}
