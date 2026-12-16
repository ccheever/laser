//! The field projection for the standalone K simulation, from the original Sim.
use exact_game_drift::{start, Args, Body, Reach};

fn main() {
    let mut sim = start(Args::default());
    let mut tick = 0;
    for arg in std::env::args().skip(1) {
        let end = arg.parse::<u64>().unwrap();
        sim.step(end - tick);
        tick = end;
        let mut h = 2166136261u32;
        let mut count = 0;
        for (entity, (body, reach)) in sim.world().query::<(&Body, &Reach)>().iter() {
            assert_eq!((entity.index, entity.generation), (count, 0));
            for v in [
                body.position.x,
                body.position.y,
                body.velocity.x,
                body.velocity.y,
                reach.distance,
            ] {
                h = (h ^ v.to_bits()).wrapping_mul(16777619);
            }
            count += 1;
        }
        assert_eq!(count, 64);
        println!("{tick} {h}");
    }
}
