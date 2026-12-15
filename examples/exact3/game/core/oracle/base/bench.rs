use super::{k, Garden};
use exact_game_core::{Identity, Sim, Tick};
use std::hint::black_box;
use std::time::Instant;

pub fn measure(name: &str, engine: &str) {
    match name {
        "roll" => roll(engine == "k"),
        _ => panic!("unknown benchmark"),
    }
}

fn roll(use_k: bool) {
    let seed = 0x984f_2df4_c469_5117;
    let mut sim = Sim::new::<Garden>((), seed, Identity::default()).unwrap();
    sim.edit(|world| {
        let start = Instant::now();
        let mut checksum = 0_u64;
        for i in 0..1_000_000_u32 {
            let at = black_box(u64::from(i).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let x = if use_k {
                k::gc_growth(seed, 0, at, i).unwrap()
            } else {
                world.roll_n_at(Tick(at), at, "growth", i)
            };
            checksum = checksum.wrapping_add(x);
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
    });
}
