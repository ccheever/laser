use exact_game_core::*;
use std::fmt::Write;

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut trace = String::new();
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    sim.edit(|world| {
        // Batches start on both sides of page boundaries. The partial
        // drain must discard the unconsumed suffix before the next push.
        for (start, batch, read) in [(0, 0, 0), (1, 255, 256), (255, 262, 517),
                                     (2, 511, 1), (257, 0, 257), (0, 1, 1)] {
            writeln!(trace, "{start} {batch} {read}").unwrap();
            for index in 0..start {
                world.teleport(Entity { index, generation: !index });
            }
            let staging = world.staging(batch).unwrap();
            let made = staging.commit();
            assert_eq!(made.len(), batch as usize);
            let got = world.queued_breaks(read);
            assert_eq!(got.len(), read);
            for e in got {
                writeln!(trace, "{} {}", e.index, e.generation).unwrap();
            }
            assert!(world.queued_breaks(1).is_empty());
        }
    });
    trace
}
