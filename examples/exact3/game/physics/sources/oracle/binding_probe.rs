// Exercise the real public check with an initialized caller World. Run
// the same example with stock, adapted and skipped K entry points.
use exact_game_collide::{Collider, Shape};
use exact_game_core::{
    math::{Pose, Quat},
    Entity, Game, Identity, Input as Tick, Sim, World,
};
use exact_game_physics_3d::{initialize, Registration};
use exact_game_physics_sources::*;
struct Scene;
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        exact_game_physics_3d::sources::register(Registration::new())
    }
    fn setup(w: &mut World, _: &()) {
        initialize(w, None);
    }
    fn tick(_: &mut World, _: &Tick, _: &()) {}
}
fn main() {
    let mut sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
    sim.edit(|w| {
        let owner = w.spawn(());
        let sensor = w.spawn(());
        w.insert(sensor, Collider::sensor(Shape::Sphere { radius: 1. }));
        let b = Binding {
            collider: owner,
            root: None,
            on: 1,
            touches: 1,
            friction: 0.,
            restitution: 1.,
        };
        let check = |label: &str, b: Binding, m, planar| {
            println!("{label} {:?}", check_binding(w, b, m, planar, |_| None));
        };
        check("valid", b, SourceMotion::Fixed, false);
        check(
            "dead_root",
            Binding {
                root: Some(Entity { generation: owner.generation + 1, ..owner }),
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        check(
            "absent",
            Binding {
                collider: Entity {
                    generation: owner.generation + 1,
                    ..owner
                },
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        check(
            "negative",
            Binding {
                friction: -f32::MIN_POSITIVE,
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        check(
            "nonfinite",
            Binding {
                friction: f32::NAN,
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        check(
            "restitution",
            Binding {
                restitution: f32::from_bits(1f32.to_bits() + 1),
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        check(
            "sensor",
            Binding {
                collider: sensor,
                ..b
            },
            SourceMotion::Fixed,
            false,
        );
        let mut p = Pose::IDENTITY;
        p.translation.x = 2097152.25;
        check(
            "domain",
            b,
            SourceMotion::Jump {
                previous: None,
                current: p,
            },
            false,
        );
        p.translation.x = 0.;
        p.rotation = Quat {
            x: 1.,
            y: 0.,
            z: 0.,
            w: 0.,
        };
        check(
            "planar",
            b,
            SourceMotion::Jump {
                previous: None,
                current: p,
            },
            true,
        );
    });
    let mut scratch = Scratch::default();
    let mut limits = exact_game_physics_core::Limits::default();
    limits.max_scratch_bytes = 64;
    scratch.reset(limits);
    for (label, count, stride) in [
        ("scratch_exact", 8, 8),
        ("scratch_over", 1, 1),
        ("scratch_mul", u64::MAX, 2),
    ] {
        let result = scratch.add(count, stride);
        println!("{label} {result:?} {}", scratch.used());
    }
}
