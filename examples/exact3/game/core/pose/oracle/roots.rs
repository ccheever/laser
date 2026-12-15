use exact_game_core::{math::{Pose,Quat,Vec3}, Game, Registration, World, Input, Sim, Identity, Transform, WorldPose};
use std::io::Write;
include!("cases.rs");

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    let mut dst = std::io::stdout().lock();
    let mut data = cases();
    let mut seed = 0xf82e_1d47u32;
    for _ in 0..64 {
        let mut f = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as i32 as f32) / 268435456.0
        };
        data.push(("seed".into(), Pose {
            translation: Vec3::new(f(), f(), f()),
            rotation: Quat {x:f(), y:f(), z:f(), w:f()},
            scale: Vec3::new(f(), f(), f())
        }));
    }
    for (_, p) in data {
        let mut sim = Sim::new::<Empty>((), 1, Identity::default()).unwrap();
        let root = sim.edit(|w| w.spawn(Transform(p)));
        for kind in 0..4u32 {
            if kind == 1 {
                sim.edit(|w| {
                    let child = w.spawn(Transform(p));
                    w.set_parent(child, Some(root)).unwrap();
                });
            }
            if kind == 2 {
                sim.edit(|w| {
                    let parent = w.spawn(Transform(Pose::IDENTITY));
                    w.set_parent(root, Some(parent)).unwrap();
                });
            }
            if kind == 3 { sim.inject_hier(exact_game_core::HierFault::CopyAsGiven); }
            sim.edit(|w| {
                let n = w.pose_admissions();
                let answer = w.admit_world_pose(root.index, &WorldPose(p));
                for word in [kind, (w.pose_admissions()-n) as u32].into_iter().chain(bits(p)).chain(bits(answer)) {
                    let canonical = if f32::from_bits(word).is_nan() {f32::NAN.to_bits()} else {word};
                    dst.write_all(&canonical.to_le_bytes()).unwrap();
                }
            });
        }
    }
}
