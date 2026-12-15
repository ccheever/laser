// Both entry points use the original file under tests/dense. The example is
// separately compiled so its exported function runs unmodified.
#[path = "twins.rs"]
mod twins;

use exact_game_core::{Component, Identity, Sim, Transform};
use twins::{Count, Heat, Layout, Spin, Step, Twins, LAYOUTS};

fn record(layout: Layout, ticks: u64) {
    let sim = Sim::new::<Twins<true>>(layout, 5, Identity::default()).unwrap();
    let dense = twins::hashes::<true>(layout, ticks);
    assert_eq!(dense, twins::hashes::<false>(layout, ticks));
    print!("layout {} {} {} {} {} {} {}", layout.n, layout.holes as u32,
           layout.empty as u32, ticks, sim.world().hz(), sim.world().len(), sim.hash());
    for hash in dense {
        print!(" {hash}");
    }
    println!();
}

fn main() {
    println!("ids {} {} {} {} {}", Count::ID, Heat::ID, Spin::ID, Step::ID, Transform::ID);
    for layout in LAYOUTS {
        record(layout, 600);
    }
    for (n, holes, empty, ticks) in [
        (0, false, false, 1), (2, false, false, 38), (6, true, false, 37),
        (11, true, true, 3), (64, true, false, 2), (512, false, true, 1),
        (1024, true, true, 2), (1025, false, true, 1),
    ] {
        record(Layout::of(n, holes, empty), ticks);
    }
    let mut seed = 0x6935_0d8c_u32;
    for _ in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        record(Layout::of(seed % 19, seed & 64 != 0, seed & 32 != 0), (seed % 4 + 1) as u64);
    }
    for ticks in [0, 1, 36, 37, 38, 600] {
        let hash = dense_digest::dense_digest(ticks);
        if ticks == 600 {
            assert_eq!(hash, 0x0e47_decd_82bc_672e);
        }
        println!("digest {ticks} {hash}");
    }
}
