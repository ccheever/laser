// Regressions for the audit of f871cbfb (F1-F4) and the wrapper
// transitions found while answering it: blend projections, an uncached
// Shake hold and Director long arcs, nested nodes and extrapolation.
use super::edges::rejected;
use super::fixtures::*;
use super::*;

pub fn findings() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let b = f32::to_bits;
    // F1. The lens shift and a clamp extent are both invalid.
    println!();
    let lens = Lens::orthographic(1e38);
    let bounds = Bounds::new(Vec2::new(-1e38, -1e38), Vec2::new(1e38, 1e38));
    let mut huge = view(0);
    huge.size = Size {
        width: 1e38,
        height: 1e-38,
    };
    huge.safe = Rect {
        x: f32::MAX,
        y: 0.,
        width: f32::MAX,
        height: 1.,
    };
    let position = sim.world().get::<WorldPose>(hero).unwrap().0.translation;
    let a = args(huge);
    new(1, lens);
    set(16, &[b(-1e38), b(-1e38), b(1e38), b(1e38)]);
    row(1, &a, 10, 0, &[]);
    rejected(
        1,
        &[&a[..], &v(position)].concat(),
        153,
        &[153, 153, b(f32::INFINITY)],
        "shift.x=inf",
        || {
            Follow::new(hero, lens)
                .bounds(bounds)
                .step(&sim.world(), &huge)
        },
    );

    let at = view(0);
    let a = args(at);
    let mut bad = at_x(0.);
    bad.camera.lens = Lens::orthographic(-5.);
    let child = [&a[..], &shot(bad)].concat();
    let invalid = [150, 150, b(-5.)];
    // F2. Framed::step copies a shot, while Framed::project validates it.
    println!();
    let mut blend = Blend::of(FixedRig(bad));
    set(5, &[7]);
    row(1, &a, 32, 0, &[]);
    answer(1, &child, blend.step(&sim.world(), &at));
    row(2, &a, 27, 0, &[]);
    rejected(2, &child, 150, &invalid, "height=-5", || {
        blend.reframe(&sim.world(), &at)
    });
    println!();
    set(5, &[5]);
    row(1, &a, 16, 3, &[0]);
    answer(1, &child, Blend::of(FixedRig(bad)).step(&sim.world(), &at));
    println!();
    set(5, &[4, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &child, 14, 0, &[]);
    answer(
        1,
        &[&a[..], &[0]].concat(),
        Shake::new::<Trauma>(FixedRig(bad), hero, |_| 0., 1).step(&sim.world(), &at),
    );
    println!();
    set(5, &[6, 1]);
    row(1, &a, 15, 0, &[]);
    row(1, &[&a[..], &[0]].concat(), 16, 3, &[0]);
    answer(
        1,
        &child,
        Director::new(vec![Box::new(FixedRig(bad))], |_| 0).step(&sim.world(), &at),
    );
    // Active shake and interpolation construct new cameras and must still refuse.
    println!();
    set(5, &[4, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &child, 14, 0, &[]);
    rejected(
        1,
        &[&a[..], &[b(1.)]].concat(),
        150,
        &invalid,
        "height=-5",
        || Shake::new::<Trauma>(FixedRig(bad), hero, |_| 1., 1).step(&sim.world(), &at),
    );
    set(5, &[5, 2, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &child, 16, 3, &[1]);
    rejected(1, &child, 150, &invalid, "height=-5", || {
        Blend::between(FixedRig(bad), FixedRig(bad), 2, Curve::Linear).step(&sim.world(), &at)
    });
    // Neither endpoint may hide its invalid lens in a valid average.
    for source_bad in [true, false] {
        let good = at_x(1.);
        let (from, to) = if source_bad { (bad, good) } else { (good, bad) };
        set(5, &[5, 2, 0, 1]);
        row(1, &a, 16, 3, &[0]);
        row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
        rejected(
            1,
            &[&a[..], &shot(from)].concat(),
            150,
            &invalid,
            "height=-5",
            || {
                Blend::between(FixedRig(from), FixedRig(to), 2, Curve::Linear)
                    .step(&sim.world(), &at)
            },
        );
    }
    std::panic::set_hook(old);

    // F3. The inactive source is replaced with the last published camera.
    println!();
    let mut d = Director::new(
        vec![Box::new(CountRig(0., 0)), Box::new(CountRig(100., 0))],
        mode_of,
    )
    .blend(10, Curve::Linear)
    .seeded(CameraFault::DirectorSkipsInactive);
    set(5, &[6, 2]);
    set(30, &[10, 0]);
    set(8, &[20]);
    for (n, choice) in [0u8, 1, 1, 1].into_iter().enumerate() {
        sim.edit(|w| w.require_mut::<Mode>(hero).0 = choice);
        let at = view(n as u64);
        let a = args(at);
        row(1, &a, 15, 0, &[]);
        let pick = [&a[..], &[u32::from(choice)]].concat();
        if n < 2 {
            row(1, &pick, 16, 3, &[0]);
            row(
                1,
                &[&a[..], &shot(at_x(n as f32 + 1.))].concat(),
                16,
                3,
                &[1],
            );
        } else {
            row(1, &pick, 16, 3, &[1]);
        }
        let result = d.step(&sim.world(), &at);
        answer(1, &[&a[..], &shot(at_x(n as f32 + 101.))].concat(), result);
    }
    // F4. Both increments that reach MAX and increments at MAX must finish.
    println!();
    for elapsed in [u32::MAX - 2, u32::MAX - 1, u32::MAX] {
        let from = at_x(1.);
        let to = at_x(11.);
        let mut r = Blend::between(FixedRig(from), FixedRig(to), u32::MAX, Curve::Step);
        set(5, &[5, u32::MAX, 4, 1]);
        r.elapse_to(elapsed);
        set(29, &[elapsed]);
        row(1, &a, 16, 3, &[0]);
        row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
        let result = r.step(&sim.world(), &at);
        row(
            1,
            &[&a[..], &shot(from)].concat(),
            if r.is_blending() { 0 } else { 19 },
            183,
            &shot(result),
        );
    }
    // Completing a blend forwards its destination even when the lens cannot
    // be used to construct a new camera. A held shot is also a copy.
    println!();
    let mut done = Blend::between(FixedRig(at_x(0.)), FixedRig(bad), 1, Curve::Linear);
    set(5, &[5, 1, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &child, 16, 3, &[1]);
    row(
        1,
        &[&a[..], &shot(at_x(0.))].concat(),
        19,
        183,
        &shot(done.step(&sim.world(), &at)),
    );
    let mut empty = at;
    empty.safe.width = 0.;
    answer(1, &args(empty), done.step(&sim.world(), &empty));

    // No targets. This projection keeps the caller's camera and cut flag.
    println!();
    let mut sim2 =
        Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let other = hero_of(&sim2.world());
    sim2.edit(|w| {
        w.despawn(other);
    });
    let prior = Shot::new(bad.camera, true, true);
    let frame = Frame::new::<Focus>(Lens::orthographic(7.));
    new(3, Lens::orthographic(7.));
    let input = [&a[..], &shot(prior), &[1, 1]].concat();
    row(3, &input, 13, 0, &[]);
    answer(3, &input, frame.reframe_shot(&sim2.world(), &at, prior));
    // The copy is not a published shot, so DropCut leaves its cut alone.
    let frame = Frame::new::<Focus>(Lens::orthographic(7.)).seeded(CameraFault::DropCut);
    new(3, Lens::orthographic(7.));
    set(8, &[24]);
    row(3, &input, 13, 0, &[]);
    answer(3, &input, frame.reframe_shot(&sim2.world(), &at, prior));

    // The director uses the same saturating counter on a running transition.
    println!();
    let mut director = Director::new(
        vec![Box::new(FixedRig(at_x(1.))), Box::new(FixedRig(at_x(11.)))],
        mode_of,
    )
    .blend(u32::MAX, Curve::Step);
    set(5, &[6, 2]);
    set(30, &[u32::MAX, 4]);
    for (n, choice) in [0u8, 1, 1].into_iter().enumerate() {
        sim.edit(|w| w.require_mut::<Mode>(hero).0 = choice);
        if n == 2 {
            director.elapse_to(u32::MAX);
            set(29, &[u32::MAX]);
        }
        let tick = view(n as u64);
        let a = args(tick);
        row(1, &a, 15, 0, &[]);
        row(1, &[&a[..], &[u32::from(choice)]].concat(), 16, 3, &[0]);
        row(1, &[&a[..], &shot(at_x(1.))].concat(), 16, 3, &[1]);
        answer(
            1,
            &[&a[..], &shot(at_x(11.))].concat(),
            director.step(&sim.world(), &tick),
        );
        assert_eq!(director.is_blending(), n == 1);
    }
}

// A resize during a blend must respect the prior motion after an empty
// step. The hook still applies when the wrapper publishes a mixed shot.
pub fn blend_projection() {
    println!();
    let sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let w = sim.world();
    let at = view(0);
    let mut empty = at;
    empty.safe.height = 0.;
    let a = args(at);
    let from = at_x(1.);
    let to = at_x(11.);
    for drop_motion in [false, true] {
        let mut r = Blend::between(FixedRig(from), FixedRig(to), 10, Curve::Linear);
        set(5, &[5, 10, 0, 1]);
        if drop_motion {
            r = r.seeded(CameraFault::DropMoving);
            set(8, &[25]);
        }
        row(1, &a, 16, 3, &[0]);
        row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
        answer(1, &[&a[..], &shot(from)].concat(), r.step(&w, &at));
        for held in [false, true] {
            if held {
                answer(1, &args(empty), r.step(&w, &empty));
            }
            for moving in [false, true] {
                let previous = Shot::new(to.camera, false, moving);
                let mut query = [&a[..], &shot(previous), &[0, u32::from(moving)]].concat();
                row(3, &query, 17, 3, &[0]);
                query[16..33].copy_from_slice(&shot(to));
                row(3, &query, 17, 3, &[1]);
                query[16..33].copy_from_slice(&shot(from));
                answer(3, &query, r.reframe_shot(&w, &at, previous));
            }
        }
    }
}

// ShakeEmptyStepsInner never caches the held camera, so every empty step
// before the first framed one steps the inner rig and shows its camera.
pub fn shake_hold() {
    println!();
    let sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let w = sim.world();
    let hero = hero_of(&w);
    let mut empty = view(0);
    empty.safe.width = 0.;
    let a = args(empty);
    let mut r = Shake::new::<Trauma>(CountRig(0., 0), hero, |_| 0., 1)
        .seeded(CameraFault::ShakeEmptyStepsInner);
    set(5, &[4, 1]);
    set(8, &[11]);
    for n in 1..=3 {
        row(1, &a, 16, 3, &[0]);
        answer(1, &[&a[..], &shot(at_x(n as f32))].concat(), r.step(&w, &empty));
    }
}

// Director transitions: the long arc, nested node counts, and a projection
// read past the end of a transition, whose extrapolated lens Rust refuses.
pub fn director_transitions() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let shot_at = |x: f32, h: f32, angle: f32| {
        let pose = Pose {
            translation: Vec3::new(x, 0., 0.),
            rotation: Quat::from_axis_angle(Vec3::Y, angle),
            ..Pose::IDENTITY
        };
        Shot::new(Camera::new(pose, Lens::orthographic(h)), false, false)
    };
    let shots = [shot_at(1., 10., 0.), shot_at(11., 5., 3.5)];
    // Steps through choices. Returns the director for further calls.
    let run = |d: &mut Director, sim: &mut Sim, choices: &[u8], nodes: bool| {
        for (n, &choice) in choices.iter().enumerate() {
            sim.edit(|w| w.require_mut::<Mode>(hero).0 = choice);
            let at = view(n as u64);
            let a = args(at);
            row(1, &a, 15, 0, &[]);
            row(1, &[&a[..], &[u32::from(choice)]].concat(), 16, 3, &[0]);
            row(1, &[&a[..], &shot(shots[0])].concat(), 16, 3, &[1]);
            let last = [&a[..], &shot(shots[1])].concat();
            let result = d.step(&sim.world(), &at);
            if nodes {
                // The saved state holds the node count at word 140.
                row(1, &last, 0, 140, &[d.blend_nodes() as u32]);
            } else {
                answer(1, &last, result);
            }
        }
    };
    let make = || {
        Director::new(
            vec![Box::new(FixedRig(shots[0])), Box::new(FixedRig(shots[1]))],
            mode_of,
        )
    };
    // BlendLongArc takes the long way between quaternions whose dot is negative.
    for long in [false, true] {
        println!();
        let mut d = make().blend(4, Curve::Linear);
        set(5, &[6, 2]);
        set(30, &[4, 0]);
        if long {
            d = d.seeded(CameraFault::BlendLongArc);
            set(8, &[13]);
        }
        run(&mut d, &mut sim, &[0, 1, 1], false);
    }
    // DirectorNestsBlends counts nested transitions; otherwise one remains.
    for nest in [false, true] {
        println!();
        let mut d = make().blend(10, Curve::Linear);
        set(5, &[6, 2]);
        set(30, &[10, 0]);
        if nest {
            d = d.seeded(CameraFault::DirectorNestsBlends);
            set(8, &[22]);
        }
        run(&mut d, &mut sim, &[0, 1, 0, 1, 1], true);
    }
    // Past its end the weight extrapolates: 10 + (5 - 10) * 3 = -5.
    println!();
    let mut d = make().blend(2, Curve::Linear);
    set(5, &[6, 2]);
    set(30, &[2, 0]);
    run(&mut d, &mut sim, &[0, 1], false);
    d.elapse_to(6);
    set(29, &[6]);
    let at = view(1);
    let a = args(at);
    row(2, &a, 17, 3, &[0]);
    row(2, &[&a[..], &shot(shots[0])].concat(), 17, 3, &[1]);
    rejected(
        2,
        &[&a[..], &shot(shots[1])].concat(),
        150,
        &[150, 150, f32::to_bits(-5.)],
        "height=-5",
        || d.reframe(&sim.world(), &at),
    );
    std::panic::set_hook(old);
}
