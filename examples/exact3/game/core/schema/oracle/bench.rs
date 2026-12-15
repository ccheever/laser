use exact_game_core::*;
use exact_game_drift::Drift;
use std::hint::black_box;
use std::time::Instant;

include!("adapter/transport.rs");

#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}

fn sample(ids: &[u64], lookup: impl Fn(u64) -> Option<&'static str>) -> (u128, u64) {
    let now = Instant::now();
    let mut sum = 0;
    for _ in 0..4000 {
        for &id in ids {
            let name = black_box(lookup(black_box(id)));
            sum += name.map_or(0, |s| s.len() as u64);
        }
    }
    (now.elapsed().as_nanos(), sum)
}

fn main() {
    let sim = Sim::new::<Drift>(Default::default(), 0, Identity::default()).unwrap();
    let w = WireLists::lists(Drift::registration().lists());
    let mut ids = w.words.chunks_exact(4).map(|p| p[1]).collect::<Vec<_>>();
    ids.extend([0, u64::MAX]);
    let rust = |id| sim.registered_name(id);
    let k = |id| {
        w.names
            .get(gc::gc_schema_name(&w.words, id).unwrap() as usize)
            .copied()
    };
    for &id in &ids {
        assert_eq!(rust(id), k(id));
    }
    println!("Drift registered names, {} lookups per sample, descriptor bytes {}, scratch bytes 0 in both lookup loops",ids.len()*4000,w.words.len()*8);
    println!("round,rust_ns,k_ns,checksum");
    for i in 0..10 {
        let (a, b) = if i % 2 == 0 {
            (sample(&ids, rust), sample(&ids, k))
        } else {
            let b = sample(&ids, k);
            (sample(&ids, rust), b)
        };
        assert_eq!(a.1, b.1);
        if i > 0 {
            println!("{i},{},{},{}", a.0, b.0, a.1);
        }
    }
}
