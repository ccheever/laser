// Compiled as a test-only child of math in separate copies of the reference
// and replacement crates. The original source files stay in the Rust tree.
use super::{look_rotation, pose, safe_rect};
use crate::{Blend, Director, Follow, Frame, Orbit, Shake};
use exact_game_core::*;
use exact_game_math::{Pose, Quat, Vec3};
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
    let rect = safe_rect(size, insets);
    writeln!(result, "{rect:?}").unwrap();
    let fail = catch_unwind(|| safe_rect(Size { width: -1., ..size }, insets)).err();
    writeln!(
        result,
        "{:?}",
        fail.as_ref().and_then(|e| e.downcast_ref::<String>())
    )
    .unwrap();
    let q = look_rotation(Vec3::new(0.5, 0., -1.), Vec3::Y);
    writeln!(result, "{q:?} {:?}", pose(Vec3::Y, Quat::IDENTITY)).unwrap();
    let at = RigTick::new(Tick(0), size, rect, Settings::default());
    let l = Lens::orthographic(7.);
    let follow = || Follow::new(e, l);
    let rigs: Vec<Box<dyn Rig>> = vec![
        Box::new(follow()),
        Box::new(Orbit::new::<Transform>(e, l, |_| (0.2, 0.1))),
        Box::new(Frame::new::<Transform>(l)),
        Box::new(Shake::new::<Transform>(follow(), e, |_| 0.5, 42)),
        Box::new(Blend::between(
            follow(),
            follow().offset(Vec3::X),
            7,
            Curve::Linear,
        )),
        Box::new(Director::new(vec![Box::new(follow())], |_| 0)),
    ];
    for mut r in rigs {
        let step = catch_unwind(AssertUnwindSafe(|| r.step(&sim.world(), &at)));
        writeln!(result, "{:?}", step.ok()).unwrap();
    }
    std::fs::write(std::env::var("CAM_SAMPLE").unwrap(), result).unwrap();
}
