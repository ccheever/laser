#![allow(dead_code, unused_imports)]
use exact_game_core::{Identity, Sim};

fn run(mut sim: Sim, values: impl Fn(&Sim) -> (u64, u64, u64)) {
    for tick in 0..12 {
        if tick != 0 {
            sim.step(1);
        }
        let (count, sum, total) = values(&sim);
        for word in [sim.tick().0, count, sum, total] {
            println!("{word}");
        }
    }
}

mod scene {
    include!("scene.rs");
    pub fn check() {
        super::run(Sim::new::<Scene>((), 0, Identity::default()).unwrap(), |_| (0, 0, 0));
    }
}
mod field {
    include!("field.rs");
    pub fn check(n: u32) {
        super::run(Sim::new::<Field>(n, 1, Identity::default()).unwrap(), |sim| {
            let w = sim.world();
            let mut sum = 0;
            let mut count = 0;
            for (_, v) in w.query::<&Value>().iter() {
                count += 1;
                sum += u64::from(v.0);
            }
            (count, sum, 0)
        });
    }
}
mod ordinary {
    include!("ordinary.rs");
    pub fn check(bytes: u32) {
        super::run(Sim::new::<Ordinary>(Args { bytes }, 0, Identity::default()).unwrap(), |sim| {
            let w = sim.world();
            let blob = w.resource::<Blob>();
            (blob.bytes.len() as u64, blob.bytes.iter().copied().map(u64::from).sum(), 0)
        });
    }
}
mod scratch {
    include!("scratch.rs");
    pub fn check(bad: bool) {
        super::run(Sim::new::<Example>(bad, 7, Identity::default()).unwrap(), |sim| {
            (0, 0, sim.world().resource::<Total>().0)
        });
    }
}
fn main() {
    scene::check();
    for n in [0, 1, 7, 64] {
        field::check(n);
        ordinary::check(n);
    }
    scratch::check(false);
    scratch::check(true);
}
