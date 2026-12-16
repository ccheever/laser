// Emit the authoritative edits separately from the optional View answers.
use exact_game_core::{math::{Pose, Vec3}, *};
use exact_game_spatial::{self as spatial, Extent};
use std::io::{self, Write};

struct Scene;
impl spatial::Grid for Scene {
    const CELL: f32 = 2.;
    const COARSE: u32 = 8;
}
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        spatial::register::<Scene>(Registration::new())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
fn emit(tag: u32, e: Entity, a: Vec3, b: Vec3) {
    let mut out = io::stdout().lock();
    for word in [tag, e.index, e.generation, a.x.to_bits(), a.y.to_bits(), a.z.to_bits(),
                 b.x.to_bits(), b.y.to_bits(), b.z.to_bits()] {
        out.write_all(&word.to_le_bytes()).unwrap();
    }
}
fn ask(w: &mut World, e: Entity) {
    match spatial::of(w).bounds(e) {
        Some(b) => emit(3, e, b.min, b.max),
        None => emit(4, e, Vec3::ZERO, Vec3::ZERO),
    }
}
fn main() {
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    sim.edit(|w| {
        let half = Vec3::new(0.25, 0.5, 0.75);
        let spawn = |w: &mut World, p| {
            let e = w.spawn((Transform(Pose {translation: p, ..Pose::IDENTITY}), Extent {half}));
            w.propagate();
            emit(1, e, p, half);
            e
        };
        let old = spawn(w, Vec3::new(-2., 5., 8.));
        let other = spawn(w, Vec3::new(3., 1., -4.));
        ask(w, old);
        ask(w, other);
        let moved = Vec3::new(7., -9., 11.);
        w.require_mut::<Transform>(old).0.translation = moved;
        w.propagate();
        emit(1, old, moved, half);
        ask(w, old);
        w.remove::<Extent>(old);
        emit(2, old, Vec3::ZERO, Vec3::ZERO);
        ask(w, old);
        w.insert(old, Extent {half});
        emit(1, old, moved, half);
        ask(w, old);
        w.despawn(old);
        emit(2, old, Vec3::ZERO, Vec3::ZERO);
        ask(w, old);
        let next = spawn(w, Vec3::new(0.125, -1., 3.5));
        assert!(next.index == old.index && next != old);
        ask(w, old);
        ask(w, next);
        ask(w, other);
    });
}
