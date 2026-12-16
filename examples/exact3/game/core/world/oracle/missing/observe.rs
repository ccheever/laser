use exact_game_core::*;
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    let mut out = String::new();
    sim.edit(|world| {
        let a = world.spawn(());
        let b = world.spawn(());
        assert!(world.alive(a));
        assert!(world.despawn(a));
        assert!(!world.alive(a));
        let next = world.spawn(());
        assert_eq!(a.index, next.index);
        assert_ne!(a.generation, next.generation);
        assert!(!world.alive(a));
        assert!(world.alive(next));
        for e in [a, b, next, Entity { index: 10, generation: 12 },
                  Entity { index: 2, generation: 0 },
                  Entity { index: b.index, generation: 1 << 31 },
                  Entity { index: u32::MAX, generation: u32::MAX }] {
            for write in [false, true] {
                let err = catch_unwind(AssertUnwindSafe(|| {
                    if write { drop(world.require_mut::<Transform>(e)); }
                    else { drop(world.require::<Transform>(e)); }
                })).expect_err("missing transform was accepted");
                let reason = err.downcast_ref::<String>().unwrap();
                writeln!(out, "{} {} {} {} {} {reason}", e.index, e.generation, u8::from(world.alive(e)),
                    u8::from(write), std::any::type_name::<Transform>()).unwrap();
            }
        }
        world.insert(next, Transform(math::Pose::IDENTITY));
        assert_eq!(world.require::<Transform>(next).0, math::Pose::IDENTITY);
        assert_eq!(world.require_mut::<Transform>(next).0, math::Pose::IDENTITY);
    });
    out
}
