use exact_game_collide as collide;
use exact_game_core::math::{Pose, Vec3};
use exact_game_core::*;
use exact_game_physics_kinematic::{self as kinematic, walk, Character, Limits};
use exact_game_spatial::Grid;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Board;
impl Grid for Board {
    const CELL: f32 = 2.0;
    const COARSE: u32 = 64;
}
impl Limits for Board {
    const PAIRS: usize = 64;
}
impl Game for Board {
    type Args = ();
    fn registration() -> Registration {
        kinematic::register::<Board>(collide::register::<Board>(Registration::new()))
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    for planar in [false, true] {
        let mut c = Character::new(0.5, 2.0);
        if planar {
            c.height = 1.0f32.next_down();
            c = c.in_plane(Vec3::new(0.0, 0.6, 0.8));
        } else {
            c.skin = f32::NAN;
        }
        let mut sim = Sim::new::<Board>((), 1, Identity::default()).unwrap();
        let mut entity = None;
        let err = catch_unwind(AssertUnwindSafe(|| {
            sim.edit(|w| {
                let e = w.spawn((Transform(Pose::IDENTITY), c));
                entity = Some(e);
                walk(w, e, Vec3::ZERO);
            });
        })).expect_err("invalid character was accepted");
        #[cfg(not(exact_kinematic_delivery_refusals))]
        {
            let text = err.downcast::<String>().expect("expected development sentence");
            assert!(text.contains(if planar {
                "plane: Some(Vec3 { x: 0.0, y: 0.6, z: 0.8 })"
            } else {
                "skin: NaN"
            }));
            println!("{text}");
        }
        #[cfg(exact_kinematic_delivery_refusals)]
        {
            use exact_game_core::data::refusal::{Argument::*, Refusal};
            let actual = *err.downcast::<Refusal>().expect("expected delivery refusal");
            let e = entity.unwrap();
            let nested = if planar {
                Refusal {
                    code: "E0327",
                    arguments: [0.0f32, 0.6, 0.8].map(|n| Float(n.to_bits())).to_vec(),
                }
            } else {
                Refusal { code: "E0326", arguments: vec![] }
            };
            let mask = actual.arguments.iter().enumerate().fold(0u32, |m, (i, a)| {
                m | ((matches!(a, Float(_)) as u32) << i)
            });
            assert_eq!(mask, 252, "E0320 float mask");
            let mut args = vec![Unsigned(e.index.into()), Unsigned(e.generation.into())];
            args.extend([c.radius, c.height, c.slope, c.step, c.snap, c.skin].map(|n| Float(n.to_bits())));
            args.push(Unsigned(c.touches.into()));
            args.push(Nested(Box::new(nested)));
            assert_eq!(actual, Refusal { code: "E0320", arguments: args });
            println!("{actual:?}");
        }
    }
}
