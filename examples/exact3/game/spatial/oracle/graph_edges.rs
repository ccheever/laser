// Compile this module in both the reference and substituted test drivers.
use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn query_diagnostics() {
    let mut sim = Sim::new::<Scattered>(
        Scatter {
            seed: 31,
            entities: 4,
            flat: false,
        },
        5,
        Identity::default(),
    )
    .unwrap();
    sim.edit(|w| {
        let graph = spatial::OverlapGrid::<Two>::default();
        let z = Vec3::ZERO;
        let nan = Vec3::new(f32::NAN, -0.0, 1.25);
        let inf = Vec3::new(0., f32::INFINITY, 0.);
        let mut messages = Vec::new();
        for (min, max) in [(z, z), (z, Vec3::splat(f32::from_bits(1))),
                           (Vec3::splat(f32::from_bits(1)), z), (nan, z), (z, inf),
                           (nan, inf), (Vec3::splat(1.), inf)] {
            let result = catch_unwind(AssertUnwindSafe(|| graph.query(w, Aabb {min,max}, |_| panic!("unexpected hit"))));
            let message = match result {
                Ok(()) => String::from("ok"),
                Err(p) => p.downcast_ref::<String>().cloned()
                    .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string()),
            };
            messages.push(message);
        }
        assert_eq!(messages, [
            "ok".to_string(), "ok".to_string(),
            format!("an in_box query's min {:?} is past its max {z:?} on an axis; give the least corner first",Vec3::splat(f32::from_bits(1))),
            format!("an in_box query's min is {nan:?}; ask with every coordinate finite"),
            format!("an in_box query's max is {inf:?}; ask with every coordinate finite"),
            format!("an in_box query's min is {nan:?}; ask with every coordinate finite"),
            format!("an in_box query's max is {inf:?}; ask with every coordinate finite"),
        ]);
    });
}
