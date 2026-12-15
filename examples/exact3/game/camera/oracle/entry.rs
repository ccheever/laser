// Compiled as a test-only child of math in separate copies of the reference
// and replacement crates. The original source files stay in the Rust tree.
use super::{look_rotation, pose, safe_rect};
use crate::{Blend, Director, Follow, Frame, Orbit, Shake};
use exact_game_core::*;
use exact_game_math::{Pose, Quat, Vec2, Vec3};
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct One;
impl Game for One {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

#[test]
fn camera_entry_observations() {
    let mut result = String::new();
    let mut sim = Sim::new::<One>((), 7, Identity::default()).unwrap();
    let e = sim.edit(|w| {
        let target = w.spawn(Transform(Pose {
            translation: Vec3::new(1.0, 3.0, 5.0),
            ..Pose::IDENTITY
        }));
        w.propagate();
        target
    });
    let size = Size {
        width: 400.,
        height: 300.,
    };
    let insets = Insets {
        left: 3.,
        top: 4.,
        right: 12.,
        bottom: 8.,
    };
    // Each scenario is isolated. The checker associates each fault with
    // this particular result, never a change elsewhere in the transcript.
    macro_rules! sample {
        ($name:expr, $body:expr) => {{
            let key = $name;
            let response = catch_unwind(AssertUnwindSafe(|| $body));
            match response {
                Ok(value) => writeln!(result, "{key}\t{value:?}").unwrap(),
                Err(p) => {
                    // The payload type is observable: a template with no
                    // argument panics with a static string.
                    let (kind, msg) = match p.downcast_ref::<String>() {
                        Some(s) => ("String", s.as_str()),
                        None => ("str", *p.downcast_ref::<&str>().unwrap()),
                    };
                    writeln!(result, "{key}\tpanic {kind} {msg:?}").unwrap();
                }
            }
        }};
    }
    sample!("rect", safe_rect(size, insets));
    sample!("refusal", safe_rect(Size { width: -1., ..size }, insets));
    sample!("pose", pose(Vec3::Y, Quat::IDENTITY));
    let rect = Rect {
        x: 3.,
        y: 4.,
        width: 385.,
        height: 288.,
    };
    let at = RigTick::new(Tick(0), size, rect, Settings::default());
    let l = Lens::orthographic(7.);
    let follow = || Follow::new(e, l);
    let orbit = || Orbit::new::<Transform>(e, l, |_| (0.2, 0.1));
    let frame = || Frame::new::<Transform>(l);
    let shake = || Shake::new::<Transform>(follow(), e, |_| 0.5, 42);
    let blend = || Blend::between(follow(), follow().offset(Vec3::X), 7, Curve::Linear);
    let director = || {
        Director::new(
            vec![Box::new(follow()), Box::new(follow().offset(Vec3::X))],
            |w| {
                usize::from(
                    w.query::<&Transform>()
                        .iter()
                        .next()
                        .unwrap()
                        .1
                         .0
                        .translation
                        .x
                        > 1.,
                )
            },
        )
    };
    let camera = |x| {
        Camera::new(
            Pose {
                translation: Vec3::new(x, 0., 0.),
                ..Pose::IDENTITY
            },
            l,
        )
    };
    let prior = Shot::new(camera(5.), true, true);
    sample!("step-1", follow().step(&sim.world(), &at));
    sample!("step-2", orbit().step(&sim.world(), &at));
    sample!("step-3", frame().step(&sim.world(), &at));
    sample!("step-4", shake().step(&sim.world(), &at));
    sample!("step-5", blend().step(&sim.world(), &at));
    sample!("step-6", director().step(&sim.world(), &at));
    sample!("op-2", follow().reframe(&sim.world(), &at));
    sample!("op-3", follow().reframe_shot(&sim.world(), &at, prior));
    sample!("op-4", {
        let mut f = follow();
        f.cut();
        f.step(&sim.world(), &at)
    });
    sample!("op-5", {
        let _ = Follow::new(e, Lens::orthographic(-1.));
    });
    sample!("op-6", look_rotation(Vec3::new(0.5, 0., -1.), Vec3::Y));
    sample!("op-7", crate::Bounds::new(Vec2::ONE, Vec2::ZERO));
    sample!("op-8", {
        let mut f = follow().seeded(crate::CameraFault::DropCut);
        f.cut();
        f.step(&sim.world(), &at)
    });
    sample!(
        "op-9",
        super::blend_camera(camera(1.), camera(5.), Curve::Linear, (1, 4), true)
    );
    sample!("op-10", {
        let _ = follow().offset(Vec3::new(f32::NAN, 0., 0.));
    });
    sample!("op-11", {
        let _ = follow().look_from(Vec3::ZERO, Vec3::Y);
    });
    sample!("op-12", {
        let _ = follow().rotation(Quat {
            x: f32::NAN,
            ..Quat::IDENTITY
        });
    });
    sample!("op-13", {
        let _ = follow().dead_zone(Vec2::new(2., 0.));
    });
    sample!("op-14", {
        let _ = follow().half_life(-1.);
    });
    sample!("op-15", {
        let _ = follow().look_ahead(-1., 0.);
    });
    sample!("op-16", {
        let _ = Follow::new(e, Lens::perspective(1., 0.1))
            .bounds(crate::Bounds::new(Vec2::ZERO, Vec2::ONE));
    });
    sample!("op-17", {
        let _ = orbit().distance(0.);
    });
    sample!("op-18", {
        let _ = orbit().pitch_limits(1., 0.);
    });
    sample!(
        "op-19",
        orbit()
            .clearance(|_: &Read, _, _| 0.4)
            .step(&sim.world(), &at)
    );
    sample!("op-20", {
        let _ = orbit().distance_half_lives(1., 0.);
    });
    sample!("op-21", {
        let _ = frame().margin(0.5);
    });
    sample!("op-22", {
        let _ = frame().limits(2., 1.);
    });
    sample!("op-23", {
        let mut f = frame();
        f.step(&sim.world(), &at);
        f.reset_work();
        f.targets_read()
    });
    sample!("op-24", {
        let _ = shake().max_translation(-Vec3::X);
    });
    sample!("op-25", {
        let _ = shake().max_rotation(-Vec3::X);
    });
    sample!("op-26", {
        let _ = shake().frequency(0.);
    });
    sample!("op-27", {
        let mut r = Blend::of(follow());
        r.blend_to(follow(), 2, Curve::Linear);
        r.is_blending()
    });
    sample!("op-28", {
        let mut r = blend();
        r.cut_to(follow());
        r.step(&sim.world(), &at)
    });
    sample!("op-29", {
        let mut r = blend();
        r.elapse_to(7);
        r.step(&sim.world(), &at);
        r.is_blending()
    });
    sample!("op-32", director().rig_mut(0).is_some());
    sample!("op-33", {
        let mut r = blend();
        r.step(&sim.world(), &at);
        r.blend_to(follow(), 4, Curve::Linear);
        r.reframe(&sim.world(), &at)
    });
    sample!("op-34", {
        let mut r = follow().seeded(crate::CameraFault::CloneSharesMotion);
        let mut copy = r.clone();
        r.cut();
        copy.step(&sim.world(), &at)
    });
    for (name, cut) in [("op-30", false), ("op-31", true)] {
        sample!(name, {
            let mut r = director().blend(10, Curve::Linear);
            if cut {
                r = r.cut_on_switch();
            }
            sim.edit(|w| w.require_mut::<Transform>(e).0.translation.x = 1.);
            r.step(&sim.world(), &at);
            sim.edit(|w| w.require_mut::<Transform>(e).0.translation.x = 2.);
            r.step(&sim.world(), &at)
        });
    }
    std::fs::write(std::env::var("CAM_SAMPLE").unwrap(), result).unwrap();
}
