#![allow(dead_code, unused_imports)]
mod pack;
use exact_game_camera::*;
use exact_game_core::math::*;
use exact_game_core::*;
use pack::*;
#[path = "script.rs"]
mod script;
use script::*;
fn row(op: u32, args: &[u32], status: u32, at: u32, expected: &[u32]) {
    print!("{op} {} {status} {at} {}", args.len(), expected.len());
    for x in args.iter().chain(expected) {
        print!(" {x}");
    }
    println!();
}
fn set(op: u32, a: &[u32]) {
    row(op, a, 0, 0, &[])
}
fn new(kind: u32, l: Lens) {
    set(5, &[&[kind][..], &lens(l)].concat());
}
fn view(t: u64) -> RigTick {
    let size = Size {
        width: 800.,
        height: 600.,
    };
    let safe = safe_rect(
        size,
        Insets {
            top: 40.,
            right: 24.,
            bottom: 64.,
            left: 96.,
        },
    );
    RigTick::new(Tick(t), size, safe, Settings::default())
}
fn args(at: RigTick) -> Vec<u32> {
    let r = at.safe;
    let mut a = [at.size.width, at.size.height, r.x, r.y, r.width, r.height]
        .map(f32::to_bits)
        .to_vec();
    a.extend([
        at.tick.0 as u32,
        (at.tick.0 >> 32) as u32,
        at.settings.reduced_motion as u32,
        0,
        0,
        at.tick.0 as u32,
        0,
        1,
        0,
        1,
    ]);
    a
}
fn answer(op: u32, a: &[u32], s: Shot) {
    row(op, a, 0, 183, &shot(s))
}
fn main() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: true }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let l = Lens::orthographic(20.);
    let mut follow = Follow::new(hero, l)
        .offset(Vec3::new(0., 0., 10.))
        .dead_zone(Vec2::new(0.25, 0.25))
        .half_life(5.)
        .look_ahead(6., 4.)
        .bounds(Bounds::new(Vec2::new(-25., -15.), Vec2::new(25., 15.)));
    new(1, l);
    set(10, &v(Vec3::new(0., 0., 10.)));
    set(13, &[0.25f32, 0.25].map(f32::to_bits));
    set(14, &[5f32.to_bits()]);
    set(15, &[6f32, 4.].map(f32::to_bits));
    set(16, &[-25f32, -15., 25., 15.].map(f32::to_bits));
    for t in 0..40 {
        sim.step(1);
        let at = view(t);
        let w = sim.world();
        let wp = w.get::<WorldPose>(hero).unwrap();
        let mut a = args(at);
        row(1, &a, 10, 0, &[]);
        a.extend(v(w.admit_world_pose(hero, &wp).translation));
        answer(1, &a, follow.step(&w, &at));
    }
    for scale in [
        1.0,
        1e20f32,
        f32::MAX,
        1e-20,
        1e-30,
        f32::MIN_POSITIVE,
        1e-45,
    ] {
        let d = Vec3::new(0., 0., -scale);
        row(
            6,
            &[v(d), v(Vec3::Y)].concat(),
            0,
            29,
            &q(look_rotation(d, Vec3::Y)),
        );
    }
    println!();
    let lens = Lens::perspective(1., 0.1);
    let mut orbit = Orbit::new::<Aim>(hero, lens, |a| (a.yaw, a.pitch))
        .distance(12.)
        .aim_half_life(5.)
        .pitch_limits(-1., 0.7)
        .clearance(|w: &Read, _, _| w.resource::<Wall>().fraction)
        .distance_half_lives(1., 10.);
    new(2, lens);
    set(17, &[12f32.to_bits()]);
    set(14, &[5f32.to_bits()]);
    set(18, &[-1f32, 0.7].map(f32::to_bits));
    set(19, &[]);
    set(20, &[1f32, 10.].map(f32::to_bits));
    sim.step(105);
    for t in 145..161 {
        sim.step(1);
        let at = view(t);
        let w = sim.world();
        let p = w
            .admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
            .translation;
        let aim = w.get::<Aim>(hero).unwrap();
        let a = args(at);
        row(1, &a, 10, 0, &[]);
        row(1, &[&a[..], &v(p)].concat(), 11, 0, &[]);
        row(
            1,
            &[&a[..], &[aim.yaw.to_bits(), aim.pitch.to_bits()]].concat(),
            12,
            91,
            &v(p),
        );
        answer(
            1,
            &[&a[..], &[w.resource::<Wall>().fraction.to_bits()]].concat(),
            orbit.step(&w, &at),
        );
    }
    for l in [l, lens] {
        println!();
        let mut frame = Frame::new::<Focus>(l)
            .limits(4., 200.)
            .margin(0.08)
            .half_life(4.);
        new(3, l);
        set(22, &[4f32, 200.].map(f32::to_bits));
        set(21, &[0.08f32.to_bits()]);
        set(14, &[4f32.to_bits()]);
        for t in 0..15 {
            sim.step(1);
            let at = view(t);
            let w = sim.world();
            let mut a = args(at);
            row(1, &a, 13, 0, &[]);
            a.resize(50, 0);
            w.query::<(&WorldPose, &Focus)>()
                .for_each_entity(|e, (p, _)| a.extend(v(w.admit_world_pose(e, p).translation)));
            answer(1, &a, frame.step(&w, &at));
        }
    }
}
