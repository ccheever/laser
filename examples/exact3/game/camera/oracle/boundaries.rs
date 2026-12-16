// Numeric and protocol boundaries found by the mutation sweep: Shake
// reads, Follow clamp and dead-zone edges, Frame tolerances, Orbit without
// its target, and the shared smoothing, wrapping and slerp helpers.
use super::fixtures::*;
use super::*;

// Shake reads: the maximum skips non-finite trauma, a source without the
// component reads zero whatever the argument words still hold, and a
// frequency with odd low phase bits uses the full 16-bit fraction.
pub fn shake_reads() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let b = f32::to_bits;
    sim.edit(|w| w.require_mut::<Trauma>(hero).0 = 0.5);
    let _ = sim.edit(|w| w.spawn((Trauma(f32::INFINITY),)));
    let bare = sim.edit(|w| w.spawn((Focus,)));
    let child = at_x(5.);
    let w = sim.world();
    let at = view(3);
    println!();
    let mut shake = Shake::max::<Trauma>(FixedRig(child), |t| t.0, 1);
    set(5, &[4, 1, 0, 1]);
    let mut a = args(at);
    row(1, &a, 16, 3, &[0]);
    a.extend(shot(child));
    row(1, &a, 14, 0, &[]);
    a.resize(50, 0);
    w.query::<&Trauma>().for_each(|c| a.push(b(c.0)));
    answer(1, &a, shake.step(&w, &at));
    // The host reports absence in word 15 and leaves the child shot after it.
    println!();
    let mut shake = Shake::new::<Trauma>(FixedRig(child), bare, |t| t.0, 1);
    set(5, &[4, 1]);
    let a = args(at);
    row(1, &a, 16, 3, &[0]);
    let mut completion = [&a[..], &shot(child)].concat();
    row(1, &completion, 14, 0, &[]);
    completion[15] = 0;
    answer(1, &completion, shake.step(&w, &at));
    // 0.3 Hz is 19661 in 16.16 fixed point, so odd ticks set phase bit 0.
    // 1e-6 Hz rounds to 0 and is raised to the smallest step, 1.
    for (tick, hz) in [(1u64, 0.3), (2, 0.3), (40000, 1e-6)] {
        println!();
        let mut shake = Shake::new::<Trauma>(FixedRig(child), hero, |t| t.0, 1).frequency(hz);
        set(5, &[4, 1]);
        set(26, &[b(hz)]);
        let at = view(tick);
        let a = args(at);
        row(1, &a, 16, 3, &[0]);
        row(1, &[&a[..], &shot(child)].concat(), 14, 0, &[]);
        answer(1, &[&a[..], &[b(0.5)]].concat(), shake.step(&w, &at));
    }
}

// Follow boundaries: bounds axes whose rounding separates the clamp tests,
// the exact edge of a dead zone, an absent target and a stuck look-ahead.
pub fn follow_edges() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let b = f32::to_bits;
    let fb = f32::from_bits;
    let mut square = view(0);
    square.size = Size {
        width: 600.,
        height: 600.,
    };
    square.safe = Rect {
        x: 0.,
        y: 0.,
        width: 600.,
        height: 600.,
    };
    let pos = |sim: &Sim| {
        let w = sim.world();
        w.admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
            .translation
    };
    let place = |sim: &mut Sim, x: f32| {
        sim.edit(|w| w.require_mut::<Transform>(hero).0.translation = Vec3::new(x, 0., 0.))
    };
    // Found by searching f32 sums. In the first hi-lo equals 2e exactly yet
    // lo+e exceeds hi-e; in the second the middle differs from lo+e; in the
    // third hi-lo exceeds 2e while lo+e equals hi-e. A square view and an
    // unrotated lens of height 2e give the x extent e exactly.
    for (lo, hi, e, x) in [
        (0x3c7647b5, 0x3e2c4e70, 0x3d9ce9f5, 0.),
        (0x45a69536, 0x4815189f, 0x478fe3f5, 5330.),
        (0x41f1b9cf, 0x41f3aab5, 0x3df872eb, 0.),
    ] {
        println!();
        let (lo, hi, e) = (fb(lo), fb(hi), fb(e));
        let lens = Lens::orthographic(2. * e);
        let bounds = Bounds::new(Vec2::new(lo, -1e6), Vec2::new(hi, 1e6));
        place(&mut sim, x);
        let mut f = Follow::new(hero, lens).bounds(bounds);
        new(1, lens);
        set(16, &[b(lo), b(-1e6), b(hi), b(1e6)]);
        let a = args(square);
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(pos(&sim))].concat(), f.step(&sim.world(), &square));
    }
    // The second step puts the target exactly on the dead zone's edge:
    // half a lens of height 4 is 2 world units, so 1 is NDC 0.5, on x and
    // then on y.
    let lens = Lens::orthographic(4.);
    for axis in [Vec3::X, Vec3::Y] {
    println!();
    let mut f = Follow::new(hero, lens).dead_zone(Vec2::new(0.5, 0.5));
    new(1, lens);
    set(13, &[b(0.5), b(0.5)]);
    for x in [0., 1.] {
        sim.edit(|w| w.require_mut::<Transform>(hero).0.translation = axis * x);
        let a = args(square);
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(pos(&sim))].concat(), f.step(&sim.world(), &square));
    }
    }
    // An entity without a pose: the host clears word 15 and leaves the rest.
    println!();
    let bare = sim.edit(|w| w.spawn((Focus,)));
    let offset = Vec3::new(1., 2., 3.);
    let mut f = Follow::new(bare, lens).offset(offset);
    new(1, lens);
    set(10, &v(offset));
    let pose = Pose {
        translation: Vec3::new(7., 8., 9.),
        ..Pose::IDENTITY
    };
    let previous = Shot::new(Camera::new(pose, lens), true, true);
    let mut q = [&args(square)[..], &shot(previous), &[1, 1]].concat();
    // As the adapter does, offer the world stamp; Follow never asks for it.
    q[14] = 1;
    row(3, &q, 10, 0, &[]);
    q[15] = 0;
    answer(3, &q, f.reframe_shot(&sim.world(), &square, previous));
    let mut a = args(square);
    row(1, &a, 10, 0, &[]);
    a[15] = 0;
    answer(1, &a, f.step(&sim.world(), &square));
    // A velocity built with no smoothing, then a look-ahead half-life of
    // f32::MAX: the weight is below the velocity's resolution, so it creeps
    // one ulp toward the new motion instead of jumping to it.
    println!();
    place(&mut sim, 0.);
    let mut f = Follow::new(hero, lens).look_ahead(5., 0.);
    new(1, lens);
    set(15, &[b(5.), b(0.)]);
    for (x, half_life) in [(0., 0.), (10., 0.), (30., f32::MAX), (50., f32::MAX)] {
        if half_life != 0. {
            f = f.look_ahead(5., half_life);
            set(15, &[b(5.), b(half_life)]);
        }
        place(&mut sim, x);
        let a = args(square);
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(pos(&sim))].concat(), f.step(&sim.world(), &square));
    }
}

// Frame's outside count at its tolerance, and an Orbit projection whose
// target has gone, under DropCut.
pub fn frame_orbit_edges() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let b = f32::to_bits;
    let mut square = view(0);
    square.size = Size {
        width: 600.,
        height: 600.,
    };
    square.safe = Rect {
        x: 0.,
        y: 0.,
        width: 600.,
        height: 600.,
    };
    // Corners at NDC 1 + 1e-4 exactly: the view is held to height 2 by the
    // limits, so NDC equals world units, and the box edge plus 1e-4 rounds
    // to the same f32.
    let edge = 1.0f32 + 1e-4f32;
    for (x, y) in [(edge, edge), (-edge, -edge), (edge, -edge), (-edge, edge)] {
        let pose = Pose {
            translation: Vec3::new(x, y, 0.),
            ..Pose::IDENTITY
        };
        let _ = sim.edit(|w| w.spawn((Focus, Transform(pose))));
    }
    println!();
    let w = sim.world();
    let lens = Lens::orthographic(1.);
    let mut f = Frame::new::<Focus>(lens).margin(0.).limits(0.5, 2.);
    new(3, lens);
    set(21, &[b(0.)]);
    set(22, &[b(0.5), b(2.)]);
    let mut q = args(square);
    row(1, &q, 13, 0, &[]);
    q.resize(50, 0);
    for (e, _) in w.query::<&Focus>().iter() {
        q.extend(v(w.admit_world_pose(e, &w.get::<WorldPose>(e).unwrap()).translation));
    }
    f.step(&w, &square);
    // The saved state holds the outside count at word 55.
    row(1, &q, 0, 55, &[f.outside_count() as u32]);
    // Under FrameBreaksLimit the near plane can set both the camera distance
    // and the minimum (one point, near 2, distance capped at 1): the fit does
    // not hold at equality, so the point on the near plane is counted.
    let lone = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let w = lone.world();
    let near = Lens::perspective(1., 2.);
    let mut f = Frame::new::<Focus>(near)
        .limits(0.5, 1.)
        .seeded(CameraFault::FrameBreaksLimit);
    new(3, near);
    set(22, &[b(0.5), b(1.)]);
    set(8, &[7]);
    let mut q = args(square);
    row(1, &q, 13, 0, &[]);
    q.resize(50, 0);
    for (e, _) in w.query::<&Focus>().iter() {
        q.extend(v(w.admit_world_pose(e, &w.get::<WorldPose>(e).unwrap()).translation));
    }
    f.step(&w, &square);
    row(1, &q, 0, 55, &[f.outside_count() as u32]);
    println!();
    let aim = Aim {
        yaw: 0.5,
        pitch: 0.25,
    };
    let start = Pose {
        translation: Vec3::new(3., 1., 2.),
        ..Pose::IDENTITY
    };
    let buddy = sim.edit(|w| w.spawn((Transform(start), aim)));
    let mut o = Orbit::new::<Aim>(buddy, lens, |a| (a.yaw, a.pitch)).seeded(CameraFault::DropCut);
    new(2, lens);
    set(8, &[24]);
    let a = args(square);
    {
        let w = sim.world();
        let p = w.admit_world_pose(buddy, &w.get::<WorldPose>(buddy).unwrap()).translation;
        row(1, &a, 10, 0, &[]);
        row(1, &[&a[..], &v(p)].concat(), 11, 0, &[]);
        answer(1, &[&a[..], &[b(aim.yaw), b(aim.pitch)]].concat(), o.step(&w, &square));
    }
    sim.edit(|w| {
        w.despawn(buddy);
    });
    let w = sim.world();
    let previous = Shot::new(Camera::new(Pose::IDENTITY, lens), true, true);
    let mut q = [&a[..], &shot(previous), &[1, 1]].concat();
    row(3, &q, 10, 0, &[]);
    q[15] = 0;
    answer(3, &q, o.reframe_shot(&w, &square, previous));
    let _ = hero;
}

// Boundaries of the shared numeric helpers, through the rigs that use them.
pub fn math_edges() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let b = f32::to_bits;
    let at = view(0);
    let a = args(at);
    let lens = Lens::orthographic(4.);
    let pos = |sim: &Sim| {
        let w = sim.world();
        w.admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
            .translation
    };
    let place = |sim: &mut Sim, x: f32| {
        sim.edit(|w| w.require_mut::<Transform>(hero).0.translation = Vec3::new(x, 0., 0.))
    };
    // Follow steps: a zero half-life snaps even where a + (b - a) is not b;
    // a half-life of 1 lands exactly the snap distance short of the goal;
    // f32::MAX leaves zero weight, so the focus leaves 0 by one ulp.
    for (half_life, xs) in [
        (0., [1e10f32, 1.]),
        (1., [-2e-4, 0.]),
        (f32::MAX, [0., 5.]),
    ] {
        println!();
        let mut f = Follow::new(hero, lens).half_life(half_life);
        new(1, lens);
        set(14, &[b(half_life)]);
        for x in xs {
            place(&mut sim, x);
            row(1, &a, 10, 0, &[]);
            answer(1, &[&a[..], &v(pos(&sim))].concat(), f.step(&sim.world(), &at));
        }
    }
    place(&mut sim, 0.);
    // Orbit aims. A yaw of 2 snaps is reached exactly halfway at a
    // half-life of 1 (with StepPastAim the snap rule is the only stop); a
    // pitch of -0 against limits starting at +0 and +0 against limits
    // ending at -0 keep their own sign; a yaw of -pi rounded down wraps.
    let snap = 1e-5f32;
    let pi_down = -f32::from_bits(0x40490fda);
    let cases: [(f32, f32, f32, Option<CameraFault>, (f32, f32), f32); 5] = [
        (1., 2. * snap, 0., None, (-1.4, 1.4), 2.),
        (1., 2. * snap, 0., Some(CameraFault::StepPastAim), (-1.4, 1.4), 2.),
        (0., 0., -0., None, (0., 1.), 0.),
        (0., 0., 0., None, (-1., -0.), 0.),
        (1., pi_down, 0., None, (-1.4, 1.4), 2.),
    ];
    for (half_life, yaw, pitch, fault, limits, _) in cases {
        println!();
        let mut o = Orbit::new::<Aim>(hero, lens, |a| (a.yaw, a.pitch))
            .aim_half_life(half_life)
            .pitch_limits(limits.0, limits.1);
        new(2, lens);
        set(14, &[b(half_life)]);
        set(18, &[b(limits.0), b(limits.1)]);
        if let Some(fault) = fault {
            o = o.seeded(fault);
            set(8, &[fault as u32 + 1]);
        }
        for aim in [(0., pitch), (yaw, pitch)] {
            sim.edit(|w| {
                *w.require_mut::<Aim>(hero) = Aim {
                    yaw: aim.0,
                    pitch: aim.1,
                }
            });
            row(1, &a, 10, 0, &[]);
            row(1, &[&a[..], &v(pos(&sim))].concat(), 11, 0, &[]);
            answer(1, &[&a[..], &[b(aim.0), b(aim.1)]].concat(), o.step(&sim.world(), &at));
        }
    }
    // Blends between rotations whose quaternion dot is exactly 0.
    println!();
    let turned = Pose {
        rotation: Quat {
            x: 1.,
            y: 0.,
            z: 0.,
            w: 0.,
        },
        ..Pose::IDENTITY
    };
    let from = Shot::new(Camera::new(Pose::IDENTITY, lens), false, false);
    let to = Shot::new(Camera::new(turned, lens), false, false);
    let mut r = Blend::between(FixedRig(from), FixedRig(to), 2, Curve::Linear);
    set(5, &[5, 2, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
    answer(1, &[&a[..], &shot(from)].concat(), r.step(&sim.world(), &at));
    // Squared lengths of exactly f32::MIN_POSITIVE are used as they are,
    // and those of the largest subnormal are rescaled first (found by
    // search: the other choice rounds differently).
    for (x, y) in [(0x1fcfbb3e, 0x1f959c97), (0x1f87b6b2, 0x1fd910fc)] {
        println!();
        let tiny = Vec3::new(f32::from_bits(x), f32::from_bits(y), 0.);
        let look = look_rotation(tiny, Vec3::Y);
        row(6, &[v(tiny), v(Vec3::Y)].concat(), 0, 29, &q(look));
        let spin = Quat {
            x: tiny.x,
            y: tiny.y,
            z: 0.,
            w: 0.,
        };
        let mut f = Follow::new(hero, lens).rotation(spin);
        new(1, lens);
        set(12, &q(spin));
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(pos(&sim))].concat(), f.step(&sim.world(), &at));
    }
    // A quaternion dot of exactly 0.9995 interpolates on the arc. At t=1/3
    // (not 1/2, where a normalized lerp equals the arc) the two differ.
    println!();
    let w = 0.9995f32;
    let near = Pose {
        rotation: Quat {
            x: (1. - w * w).sqrt(),
            y: 0.,
            z: 0.,
            w,
        },
        ..Pose::IDENTITY
    };
    let to = Shot::new(Camera::new(near, lens), false, false);
    let mut r = Blend::between(FixedRig(from), FixedRig(to), 3, Curve::Linear);
    set(5, &[5, 3, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
    answer(1, &[&a[..], &shot(from)].concat(), r.step(&sim.world(), &at));
    // Ticks and revisions past 2^32 keep their high words in the sample:
    // a projection at the same tick and revision reuses it, asking nothing.
    println!();
    let mut late = view((1u64 << 32) + 5);
    late.safe = at.safe;
    let mut q = args(late);
    // Revision and world tick high words; Rust's answer does not depend on them.
    q[10] = 1;
    q[12] = 1;
    let mut f = Frame::new::<Focus>(lens);
    new(3, lens);
    row(1, &q, 13, 0, &[]);
    let mut done = q.clone();
    done.resize(50, 0);
    done.extend(v(pos(&sim)));
    answer(1, &done, f.step(&sim.world(), &late));
    let c = f.reframe(&sim.world(), &late).unwrap();
    // The host lends the stored sample with every call.
    row(2, &done, 0, 183, &shot(Shot::new(c, false, false))[..15]);
    // A zero view size with a non-empty safe rectangle holds, and the
    // reverse too: each dimension alone decides.
    for (w, h, sw, sh) in [(0., 600., 100., 100.), (800., 0., 100., 100.), (800., 600., 0., 100.), (800., 600., 100., 0.)] {
        println!();
        let mut tick = at;
        tick.size = Size { width: w, height: h };
        tick.safe = Rect { x: 0., y: 0., width: sw, height: sh };
        let mut f = Follow::new(hero, lens);
        new(1, lens);
        answer(1, &args(tick), f.step(&sim.world(), &tick));
    }
    std::panic::set_hook(old);
}
