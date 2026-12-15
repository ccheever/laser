//! Compare state on every tick and the individual benchmark hash.
use exact_game_drift::{run, start, Args, Seeded};

fn main() {
    for (bodies, movers, drifters, clustered, extra_roll, seeded) in [
        (64, 2, 3, false, 0, Seeded::None),
        (512, 1, 2, false, 0, Seeded::None),
        (1, 0, 0, false, 0, Seeded::None),
        (67, 3, 2, true, 1, Seeded::None),
        (33, 1, 0, false, 0, Seeded::Stream),
        (31, 2, 3, false, 0, Seeded::WriteAll),
    ] {
        let args = Args {
            bodies,
            movers,
            drifters,
            clustered,
            extra_roll,
            seeded,
        };
        let mut sim = start(args);
        println!("{args:?} pinned120={:016x}", run(&args, 120));
        println!("0 {:016x}", sim.hash());
        for i in 1..=600 {
            sim.step(1);
            println!("{i} {:016x}", sim.hash());
        }
    }
}
