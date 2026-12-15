use super::*;

fn rejected<T>(
    op: u32,
    a: &[u32],
    status: u32,
    fields: &[u32],
    message: &str,
    call: impl FnOnce() -> T,
) {
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
        .err()
        .expect("expected refusal");
    // Built for delivery refusals, a refusal is the typed value itself.
    if let Some(r) = e.downcast_ref::<exact_game_core::data::refusal::Refusal>() {
        eprintln!("{r:?}");
        return row(op, a, status, 0, fields);
    }
    let text = e
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| e.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(text.contains(message), "{text}");
    eprintln!("{text}");
    row(op, a, status, 0, fields);
}

pub fn cases() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let l = Lens::orthographic(10.);
    let perspective = Lens::perspective(1., 0.1);
    let b = f32::to_bits;
    let nan = f32::NAN;
    println!();
    new(1, l);
    let follow = || Follow::new(hero, l);
    rejected(6, &[0; 6], 364, &[364], "direction must", || {
        look_rotation(Vec3::ZERO, Vec3::ZERO)
    });
    rejected(
        6,
        &[v(Vec3::Y), v(Vec3::Y)].concat(),
        365,
        &[365],
        "parallel",
        || look_rotation(Vec3::Y, Vec3::Y),
    );
    rejected(6, &[b(nan)], 105, &[360, 105], "look_rotation", || {
        look_rotation(Vec3::new(nan, 0., 0.), Vec3::Y)
    });
    rejected(
        7,
        &[0, 0, 0, b(nan)],
        107,
        &[360, 107],
        "bounds must be finite",
        || Bounds::new(Vec2::ZERO, Vec2::new(0., nan)),
    );
    rejected(7, &[b(1.)], 366, &[366], "invalid bounds", || {
        Bounds::new(Vec2::new(1., 0.), Vec2::ZERO)
    });
    rejected(10, &[b(nan)], 108, &[360, 108], "follow offset", || {
        follow().offset(Vec3::new(nan, 0., 0.))
    });
    rejected(12, &[0; 4], 363, &[363, 106], "non-zero", || {
        follow().rotation(Quat {
            x: 0.,
            y: 0.,
            z: 0.,
            w: 0.,
        })
    });
    rejected(12, &[b(nan)], 106, &[360, 106], "follow rotation", || {
        follow().rotation(Quat {
            x: nan,
            ..Quat::IDENTITY
        })
    });
    rejected(13, &[b(1.0f32.next_up())], 368, &[368], "dead zone", || {
        follow().dead_zone(Vec2::new(1.0f32.next_up(), 0.))
    });
    rejected(14, &[b(-1.)], 109, &[361, 109], "follow half", || {
        follow().half_life(-1.)
    });
    rejected(15, &[0, b(nan)], 110, &[361, 110], "look_ahead", || {
        follow().look_ahead(0., nan)
    });
    let invalid = Vec3::new(nan, 0., 0.);
    rejected(
        6,
        &[v(Vec3::ZERO), v(invalid)].concat(),
        105,
        &[360, 105],
        "look_rotation",
        || look_rotation(Vec3::ZERO, invalid),
    );
    rejected(
        7,
        &[b(2.), 0, 0, b(nan)],
        107,
        &[360, 107],
        "bounds must be finite",
        || Bounds::new(Vec2::new(2., 0.), Vec2::new(0., nan)),
    );
    rejected(
        11,
        &[v(invalid), v(invalid)].concat(),
        108,
        &[360, 108],
        "follow offset",
        || follow().look_from(invalid, invalid),
    );
    rejected(
        11,
        &[v(Vec3::ZERO), v(invalid)].concat(),
        105,
        &[360, 105],
        "look_rotation",
        || follow().look_from(Vec3::ZERO, invalid),
    );
    rejected(
        13,
        &[0, b(-f32::from_bits(1))],
        368,
        &[368],
        "dead zone",
        || follow().dead_zone(Vec2::new(0., -f32::from_bits(1))),
    );
    rejected(15, &[b(-1.), 0], 110, &[361, 110], "look_ahead", || {
        follow().look_ahead(-1., 0.)
    });
    set(13, &[b(1.), b(1.)]);
    set(15, &[0, 0]);
    new(1, perspective);
    rejected(16, &[0; 4], 369, &[369], "orthographic", || {
        Follow::new(hero, perspective).bounds(Bounds::new(Vec2::ZERO, Vec2::ZERO))
    });
    new(1, l);
    let tilt = Quat::from_axis_angle(Vec3::X, 0.5);
    let bounds = Bounds::new(Vec2::ZERO, Vec2::ZERO);
    set(16, &[0; 4]);
    rejected(12, &q(tilt), 367, &[367], "XY plane", || {
        follow().bounds(bounds).rotation(tilt)
    });
    rejected(
        11,
        &[v(Vec3::X), v(Vec3::Y)].concat(),
        367,
        &[367],
        "XY plane",
        || follow().bounds(bounds).look_from(Vec3::X, Vec3::Y),
    );
    new(1, perspective);
    set(12, &q(tilt));
    rejected(16, &[0; 4], 369, &[369], "orthographic", || {
        Follow::new(hero, perspective).rotation(tilt).bounds(bounds)
    });
    new(1, l);
    set(12, &q(tilt));
    rejected(16, &[0; 4], 367, &[367], "XY plane", || {
        follow()
            .rotation(tilt)
            .bounds(Bounds::new(Vec2::ZERO, Vec2::ZERO))
    });
    new(2, l);
    let orbit = || Orbit::new::<Aim>(hero, l, |a| (a.yaw, a.pitch));
    rejected(10, &[b(nan)], 108, &[360, 208], "pivot_offset", || {
        orbit().pivot_offset(Vec3::new(nan, 0., 0.))
    });
    rejected(14, &[b(-1.)], 109, &[361, 209], "aim_half_life", || {
        orbit().aim_half_life(-1.)
    });
    rejected(17, &[0], 111, &[362, 111, 0], "orbit distance", || {
        orbit().distance(0.)
    });
    rejected(18, &[0, b(nan)], 112, &[360, 112], "pitch_limits", || {
        orbit().pitch_limits(0., nan)
    });
    let pole = std::f32::consts::FRAC_PI_2;
    for (lo, hi) in [(-pole, 0.), (0., pole), (1., 0.)] {
        rejected(18, &[b(lo), b(hi)], 375, &[375], "pitch limits", || {
            orbit().pitch_limits(lo, hi)
        });
    }
    rejected(
        18,
        &[b(pole), b(f32::NEG_INFINITY)],
        112,
        &[360, 112],
        "pitch_limits",
        || orbit().pitch_limits(pole, f32::NEG_INFINITY),
    );
    let inside = pole.next_down();
    let _ = orbit().pitch_limits(-inside, inside);
    set(18, &[b(-inside), b(inside)]);
    set(18, &[0, 0]);
    rejected(
        20,
        &[b(-1.), 0],
        113,
        &[361, 113],
        "distance half-life",
        || orbit().distance_half_lives(-1., 0.),
    );
    rejected(20, &[b(1.), 0], 376, &[376], "recover", || {
        orbit().distance_half_lives(1., 0.)
    });
    rejected(
        20,
        &[0, b(-1.)],
        113,
        &[361, 113],
        "distance half-life",
        || orbit().distance_half_lives(0., -1.),
    );
    set(20, &[0, 0]);
    let frame = || Frame::new::<Focus>(l);
    new(3, l);
    rejected(14, &[b(nan)], 109, &[361, 309], "frame half", || {
        frame().half_life(nan)
    });
    rejected(21, &[b(0.5)], 372, &[372], "margin", || frame().margin(0.5));
    rejected(22, &[0, b(1.)], 114, &[362, 114, 0], "frame min", || {
        frame().limits(0., 1.)
    });
    rejected(
        22,
        &[b(1.), b(-1.)],
        115,
        &[362, 115, b(-1.)],
        "frame max",
        || frame().limits(1., -1.),
    );
    rejected(22, &[b(2.), b(1.)], 373, &[373], "frame limits", || {
        frame().limits(2., 1.)
    });
    rejected(22, &[0, b(-1.)], 114, &[362, 114, 0], "frame min", || {
        frame().limits(0., -1.)
    });
    rejected(12, &[0; 4], 363, &[363, 206], "frame rotation", || {
        frame().rotation(Quat {
            x: 0.,
            y: 0.,
            z: 0.,
            w: 0.,
        })
    });
    rejected(21, &[b(-f32::from_bits(1))], 372, &[372], "margin", || {
        frame().margin(-f32::from_bits(1))
    });
    set(21, &[b(0.5f32.next_down())]);
    set(22, &[b(1.), b(1.)]);
    set(5, &[4]);
    let shake = || Shake::new::<Trauma>(Still(0), hero, |t| t.0, 0);
    rejected(24, &[b(-1.)], 116, &[361, 116], "translation", || {
        shake().max_translation(Vec3::new(-1., 0., 0.))
    });
    rejected(25, &[b(-1.)], 116, &[361, 216], "rotation", || {
        shake().max_rotation(Vec3::new(-1., 0., 0.))
    });
    rejected(26, &[0], 117, &[362, 117, 0], "frequency must be >", || {
        shake().frequency(0.)
    });
    let high = 65536.0f32.next_up();
    rejected(26, &[b(high)], 377, &[377], "frequency must be <=", || {
        shake().frequency(high)
    });
    rejected(
        26,
        &[b(f32::INFINITY)],
        117,
        &[362, 117, b(f32::INFINITY)],
        "frequency must be >",
        || shake().frequency(f32::INFINITY),
    );
    set(26, &[b(65536.)]);
    set(26, &[1]);
    rejected(5, &[6], 370, &[370], "at least one", || {
        Director::new(vec![], mode_of)
    });
    let at = view(0);
    let a = args(at);
    set(5, &[6, 1]);
    row(1, &a, 15, 0, &[]);
    rejected(
        1,
        &[&a[..], &[1]].concat(),
        371,
        &[371, 371, 1, 0, 1],
        "out of range",
        || Director::new(vec![Box::new(Still(0))], |_| 1).step(&sim.world(), &at),
    );
    // A wide index with a valid low word must still be rejected.
    let mut director = Director::new(vec![Box::new(Still(0))], |_| 1usize << 32);
    set(5, &[6, 1]);
    assert!(director.rig_mut(0).is_some());
    set(32, &[0, 0]);
    assert!(director.rig_mut(1usize << 32).is_none());
    row(32, &[0, 1], 1, 0, &[]);
    row(1, &a, 15, 0, &[]);
    rejected(
        1,
        &[&a[..], &[0, 1]].concat(),
        371,
        &[371, 371, 0, 1, 1],
        "4294967296",
        || director.step(&sim.world(), &at),
    );
    std::panic::set_hook(old);
    println!();
    for h in [64f32, 64f32.next_up()] {
        let mut r = follow().half_life(h);
        new(1, l);
        set(14, &[b(h)]);
        for x in [0., 100.] {
            let p = Vec3::new(x, 0., 0.);
            sim.edit(|w| w.require_mut::<Transform>(hero).0.translation = p);
            row(1, &a, 10, 0, &[]);
            answer(1, &[&a[..], &v(p)].concat(), r.step(&sim.world(), &at));
        }
    }
    let mut r = orbit().aim_half_life(2.);
    new(2, l);
    set(14, &[b(2.)]);
    for yaw in [0., -std::f32::consts::PI] {
        sim.edit(|w| w.require_mut::<Aim>(hero).yaw = yaw);
        row(1, &a, 10, 0, &[]);
        row(
            1,
            &[&a[..], &v(Vec3::new(100., 0., 0.))].concat(),
            11,
            0,
            &[],
        );
        answer(
            1,
            &[&a[..], &[b(yaw), 0]].concat(),
            r.step(&sim.world(), &at),
        );
    }
    let mut mix = Blend::of(Still(0));
    set(5, &[5]);
    mix.blend_to(Still(2), 2, Curve::Linear);
    row(27, &[2, 0], 25, 0, &[]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(still(2))].concat(), 16, 3, &[1]);
    answer(
        1,
        &[&a[..], &shot(still(0))].concat(),
        mix.step(&sim.world(), &at),
    );
    let w = sim.world();
    let p = w
        .admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
        .translation;
    let mut fr = frame();
    new(3, l);
    row(2, &a, 13, 0, &[]);
    let mut pts = a.clone();
    pts.resize(50, 0);
    pts.extend(v(p));
    let c = fr.reframe(&w, &at).unwrap();
    row(2, &pts, 0, 183, &shot(Shot::new(c, false, false))[..15]);
    answer(1, &pts, fr.step(&w, &at));
}

pub fn cold() {
    println!();
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let l = Lens::perspective(1., 0.1);
    let at = view(9);
    let mut a = args(at);
    let p = Vec3::new(1., 2., 3.);
    sim.edit(|w| {
        w.require_mut::<Transform>(hero).0.translation = p;
        w.require_mut::<Aim>(hero).yaw = 0.75;
    });
    let w = sim.world();
    let orbit = || Orbit::new::<Aim>(hero, l, |a| (a.yaw, a.pitch));
    let rig = orbit().clearance(|_: &Read, _, _| 0.4);
    let aim = [0.75f32.to_bits(), 0];
    new(2, l);
    set(19, &[]);
    for i in 0..3 {
        if i == 2 {
            a[13] = 0
        }
        row(2, &a, 10, 0, &[]);
        row(2, &[&a[..], &v(p)].concat(), 11, 0, &[]);
        let mut done = [&a[..], &aim].concat();
        if i != 1 {
            row(2, &done, 12, 0, &[]);
            done[16] = 0.4f32.to_bits();
        }
        let c = rig.reframe(&w, &at).unwrap();
        row(2, &done, 0, 183, &shot(Shot::new(c, false, false))[..15]);
    }
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    new(2, l);
    set(19, &[]);
    row(1, &a, 10, 0, &[]);
    row(1, &[&a[..], &v(p)].concat(), 11, 0, &[]);
    row(1, &[&a[..], &aim].concat(), 12, 0, &[]);
    rejected(
        1,
        &[&a[..], &[f32::NAN.to_bits()]].concat(),
        121,
        &[360, 121],
        "Clearance::clear",
        || orbit().clearance(|_: &Read, _, _| f32::NAN).step(&w, &at),
    );
    new(2, l);
    row(1, &a, 10, 0, &[]);
    row(1, &[&a[..], &v(p)].concat(), 11, 0, &[]);
    rejected(
        1,
        &[&a[..], &[f32::INFINITY.to_bits()]].concat(),
        120,
        &[360, 120],
        "aim angles",
        || Orbit::new::<Aim>(hero, l, |_| (f32::INFINITY, 0.)).step(&w, &at),
    );
    std::panic::set_hook(old);
    let mut frame = Frame::new::<Transform>(l);
    new(3, l);
    let mut query = args(at);
    row(2, &query, 13, 0, &[]);
    query.resize(50, 0);
    query.extend(v(p));
    row(2, &query, 0, 101, &[1]);
    let c = frame.reframe(&w, &at).unwrap();
    row(2, &query, 0, 183, &shot(Shot::new(c, false, false))[..15]);
    answer(1, &query, frame.step(&w, &at));
    let mut follow = Follow::new(hero, l);
    new(1, l);
    row(1, &a, 10, 0, &[]);
    answer(1, &[&a[..], &v(p)].concat(), follow.step(&w, &at));
    sim.edit(|w| {
        w.despawn(hero);
    });
    let w = sim.world();
    let mut absent = args(at);
    absent[15] = 0;
    new(1, l);
    row(2, &absent, 10, 0, &[]);
    let cold = Follow::new(hero, l);
    let c = cold.reframe(&w, &at).unwrap();
    row(
        2,
        &[&absent[..], &v(p)].concat(),
        0,
        183,
        &shot(Shot::new(c, false, false))[..15],
    );
    let mut empty = Frame::new::<Focus>(l);
    new(3, l);
    empty.cut();
    set(4, &[]);
    let a = args(at);
    row(1, &a, 13, 0, &[]);
    for _ in 0..2 {
        answer(1, &a, empty.step(&w, &at))
    }
}

pub fn children() {
    println!();
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let at = view(7);
    let a = args(at);
    let mut missing = a.clone();
    missing[15] = 0;
    let blend = Blend::between(Still(0), Still(1), 5, Curve::Linear);
    set(5, &[5, 5, 0, 1]);
    row(2, &a, 17, 3, &[1]);
    row(2, &missing, 17, 3, &[0]);
    assert!(blend.reframe(&sim.world(), &at).is_none());
    row(2, &missing, 1, 0, &[]);
    let mut shake = Shake::new::<Trauma>(Still(0), hero, |x| x.0, 12);
    sim.edit(|w| w.require_mut::<Trauma>(hero).0 = 0.7);
    set(5, &[4, 12, 0, 0]);
    let child = [&a[..], &shot(still(0))].concat();
    for _ in 0..2 {
        row(1, &a, 16, 3, &[0]);
        row(1, &child, 14, 0, &[]);
        answer(
            1,
            &[&a[..], &[0.7f32.to_bits()]].concat(),
            shake.step(&sim.world(), &at),
        );
        row(2, &a, 17, 3, &[0]);
        let c = shake.reframe(&sim.world(), &at).unwrap();
        row(2, &child, 0, 183, &shot(Shot::new(c, false, false))[..15]);
    }
    let mut d = Director::new(vec![Box::new(Still(0)), Box::new(Still(1))], mode_of)
        .blend(5, Curve::Linear);
    set(5, &[6, 2]);
    set(30, &[5, 0]);
    for (i, pick) in [0u8, 1, 0].into_iter().enumerate() {
        sim.edit(|w| w.require_mut::<Mode>(hero).0 = pick);
        let w = sim.world();
        row(1, &a, 15, 0, &[]);
        row(1, &[&a[..], &[pick as u32]].concat(), 16, 3, &[0]);
        row(1, &child, 16, 3, &[1]);
        answer(1, &[&a[..], &shot(still(1))].concat(), d.step(&w, &at));
        row(2, &a, 17, 3, &[0]);
        if i == 1 {
            row(2, &child, 17, 3, &[1]);
        }
        let c = d.reframe(&w, &at).unwrap();
        row(
            2,
            &[&a[..], &shot(still(pick as u32))].concat(),
            0,
            183,
            &shot(Shot::new(c, false, false))[..15],
        );
    }
}

pub fn invalid_geometry() {
    println!();
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let l = Lens::orthographic(1.);
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let b = f32::to_bits;
    for (bad, status, who, bits) in [
        (Lens::perspective(0., -1.), 151, "fov_y in", 0),
        (Lens::orthographic(-1.), 150, "height=-1", b(-1.)),
        (
            Lens::perspective(std::f32::consts::PI, 0.1),
            151,
            "fov_y in",
            b(std::f32::consts::PI),
        ),
        (Lens::perspective(0.5, -1.), 152, "near=-1", b(-1.)),
    ] {
        rejected(
            5,
            &[&[1][..], &lens(bad)].concat(),
            status,
            &[status, status, bits],
            who,
            || Follow::new(hero, bad),
        );
    }
    let mut at = view(4);
    at.size = Size {
        width: 1.,
        height: 1.,
    };
    at.safe = Rect {
        x: 0.,
        y: 0.,
        width: 1.,
        height: 1.,
    };
    let w = sim.world();
    let p = w
        .admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
        .translation;
    let extreme = Lens::perspective(3., f32::MAX);
    new(3, extreme);
    let mut input = args(at);
    row(1, &input, 13, 0, &[]);
    input.resize(50, 0);
    input.extend(v(p));
    rejected(1, &input, 122, &[360, 122], "frame points nearer", || {
        Frame::new::<Focus>(extreme).step(&w, &at)
    });
    // A view so thin that both NDC half-extents underflow fits no height.
    // The fit leaves NaN, which Lens::orthographic refuses in a leaf rig.
    let mut thin = at;
    thin.size = Size {
        width: 1e-8,
        height: 3e38,
    };
    thin.safe = Rect {
        x: 0.,
        y: 0.,
        width: 1e-8,
        height: 1e-8,
    };
    let ortho = Lens::orthographic(7.);
    new(3, ortho);
    let mut input = args(thin);
    row(1, &input, 13, 0, &[]);
    input.resize(50, 0);
    input.extend(v(p));
    rejected(1, &input, 150, &[150, 150, b(f32::NAN)], "height=NaN", || {
        Frame::new::<Focus>(ortho).step(&w, &thin)
    });
    for x in [true, false] {
        let mut tick = at;
        if x {
            tick.safe.x = f32::MAX;
        } else {
            tick.safe.y = f32::MAX;
        }
        let (status, value, msg) = if x {
            (153, f32::INFINITY, "shift.x=inf")
        } else {
            (154, f32::NEG_INFINITY, "shift.y=-inf")
        };
        let a = args(tick);
        new(1, l);
        row(1, &a, 10, 0, &[]);
        rejected(
            1,
            &[&a[..], &v(p)].concat(),
            status,
            &[status, status, b(value)],
            msg,
            || Follow::new(hero, l).step(&w, &tick),
        );
    }
    for i in [0, 1, 2, 3] {
        let mut vals = [0., 0., 1., 1.];
        vals[i] = f32::NAN;
        let bounds = Bounds {
            min: Vec2::new(vals[0], vals[1]),
            max: Vec2::new(vals[2], vals[3]),
        };
        let a = args(at);
        new(1, l);
        set(16, &vals.map(b));
        row(1, &a, 10, 0, &[]);
        let (lo, hi) = if i < 2 {
            (f32::NAN, 0.5)
        } else {
            (0.5, f32::NAN)
        };
        rejected(
            1,
            &[&a[..], &v(p)].concat(),
            119,
            &[10, 119, b(lo), b(hi)],
            &format!("min = {lo:?}, max = {hi:?}"),
            || Follow::new(hero, l).bounds(bounds).step(&w, &at),
        );
    }
    new(1, l);
    let mut bad = at;
    bad.safe.width = -1.;
    bad.safe.y = f32::NAN;
    bad.size.height = -1.;
    rejected(1, &args(bad), 101, &[361, 101], "view size", || {
        Follow::new(hero, l).step(&w, &bad)
    });
    bad.size.height = 0.;
    rejected(
        1,
        &args(bad),
        103,
        &[360, 103],
        "safe rect must be finite",
        || Follow::new(hero, l).step(&w, &bad),
    );
    bad.safe.y = 0.;
    rejected(
        1,
        &args(bad),
        104,
        &[361, 104],
        "safe rect must be >=",
        || Follow::new(hero, l).step(&w, &bad),
    );
    for (i, status, msg) in [
        (0, 101, "view size"),
        (2, 103, "safe rect must be finite"),
        (5, 104, "safe rect must be >="),
    ] {
        let mut tick = at;
        match i {
            0 => tick.size.width = -1.,
            2 => tick.safe.x = f32::INFINITY,
            _ => tick.safe.height = -1.,
        }
        rejected(
            1,
            &args(tick),
            status,
            &[if status == 103 { 360 } else { 361 }, status],
            msg,
            || Follow::new(hero, l).step(&w, &tick),
        );
    }
    new(3, l);
    rejected(
        12,
        &[b(f32::NAN)],
        106,
        &[360, 206],
        "frame rotation",
        || {
            Frame::new::<Focus>(l).rotation(Quat {
                x: f32::NAN,
                ..Quat::IDENTITY
            })
        },
    );
    std::panic::set_hook(old);
    let mut shake = Shake::max::<Trauma>(Still(0), |t| t.0, u64::MAX).frequency(65536.);
    set(5, &[4, u32::MAX, u32::MAX, 1]);
    set(26, &[b(65536.)]);
    for trauma in [0.8, f32::NAN, 0., 1.1] {
        sim.edit(|w| w.require_mut::<Trauma>(hero).0 = trauma);
        let w = sim.world();
        let mut a = args(view(u64::MAX));
        row(1, &a, 16, 3, &[0]);
        a.extend(shot(still(0)));
        row(1, &a, 14, 0, &[]);
        a.resize(50, 0);
        w.query::<&Trauma>().for_each(|c| a.push(b(c.0)));
        answer(1, &a, shake.step(&w, &view(u64::MAX)));
    }
}

pub fn retained_follow() {
    println!();
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let l = Lens::orthographic(10.);
    let at = view(4);
    let mut huge = at;
    huge.size = Size {
        width: f32::MAX,
        height: 0.25,
    };
    huge.safe = Rect {
        x: 0.,
        y: 0.,
        width: f32::MAX,
        height: 0.25,
    };
    let w = sim.world();
    let p = w
        .admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap())
        .translation;
    let mut follow = Follow::new(hero, l).dead_zone(Vec2::ONE);
    new(1, l);
    set(13, &[1f32.to_bits(); 2]);
    for tick in [huge, at] {
        let a = args(tick);
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(p)].concat(), follow.step(&w, &tick));
    }
    // A seeded cut leaves the old focus in the dead zone. That early
    // return publishes the pending cut directly, even with DropCut set.
    set(8, &[17]);
    set(4, &[]);
    set(8, &[24]);
    let mut follow = follow.seeded(CameraFault::CutSkipsReset);
    follow.cut();
    let mut follow = follow.seeded(CameraFault::DropCut);
    let mut a = args(at);
    row(1, &a, 10, 0, &[]);
    answer(1, &[&a[..], &v(p)].concat(), follow.step(&w, &at));
    // Follow projects with Rust's default reframe_shot, which keeps the
    // caller's flags. Neither seeded drop applies to a projection.
    for (tag, fault) in [(24, CameraFault::DropCut), (25, CameraFault::DropMoving)] {
        let mut f = Follow::new(hero, l).seeded(fault);
        new(1, l);
        set(8, &[tag]);
        let a = args(at);
        row(1, &a, 10, 0, &[]);
        answer(1, &[&a[..], &v(p)].concat(), f.step(&w, &at));
        let previous = Shot::new(Camera::new(Pose::IDENTITY, l), true, true);
        let query = [&a[..], &shot(previous), &[1, 1]].concat();
        answer(3, &query, f.reframe_shot(&w, &at, previous));
    }
    let offset = Vec3::new(4., 2., 1.);
    let mut follow = follow.offset(offset);
    set(10, &v(offset));
    sim.edit(|w| {
        w.despawn(hero);
    });
    a[15] = 0;
    row(1, &a, 10, 0, &[]);
    answer(1, &a, follow.step(&sim.world(), &at));
}

pub fn thresholds() {
    println!();
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let e = hero_of(&sim.world());
    let b = f32::to_bits;
    let tiny = f32::from_bits(1);
    let ortho = Lens::orthographic(tiny);
    for lens_ok in [
        ortho,
        Lens::perspective(tiny, tiny),
        Lens::perspective(std::f32::consts::PI.next_down(), tiny),
    ] {
        let _ = Follow::new(e, lens_ok);
        new(1, lens_ok);
    }
    for (bad, status, text) in [
        (Lens::orthographic(0.), 150, "height=0"),
        (Lens::perspective(1., 0.), 152, "near=0"),
    ] {
        rejected(
            5,
            &[&[1][..], &lens(bad)].concat(),
            status,
            &[status, status, 0],
            text,
            || Follow::new(e, bad),
        );
    }
    let follow = || Follow::new(e, ortho);
    new(1, ortho);
    let _ = follow()
        .dead_zone(Vec2::ZERO)
        .half_life(0.)
        .look_ahead(0., 0.);
    set(13, &[0, 0]);
    set(14, &[0]);
    set(15, &[0, 0]);
    rejected(14, &[b(-tiny)], 109, &[361, 109], "follow half", || {
        follow().half_life(-tiny)
    });
    rejected(15, &[0, b(-tiny)], 110, &[361, 110], "look_ahead", || {
        follow().look_ahead(0., -tiny)
    });
    let bounds = Bounds::new(Vec2::ZERO, Vec2::ZERO);
    row(7, &[0; 4], 0, 0, &[]);
    rejected(
        7,
        &[0, b(tiny), 0, 0],
        366,
        &[366],
        "invalid bounds",
        || Bounds::new(Vec2::new(0., tiny), Vec2::ZERO),
    );
    set(16, &[0; 4]);
    for x in [true, false] {
        let tilt = |v| {
            if x {
                Quat {
                    x: v,
                    ..Quat::IDENTITY
                }
            } else {
                Quat {
                    y: v,
                    ..Quat::IDENTITY
                }
            }
        };
        let ok = tilt(0.00005);
        let bad = tilt(0.00005f32.next_up());
        let _ = follow().bounds(bounds).rotation(ok);
        set(12, &q(ok));
        rejected(12, &q(bad), 367, &[367], "XY plane", || {
            follow().bounds(bounds).rotation(bad)
        });
    }
    new(2, ortho);
    let orbit = || Orbit::new::<Aim>(e, ortho, |a| (a.yaw, a.pitch));
    let _ = orbit()
        .distance(tiny)
        .aim_half_life(0.)
        .distance_half_lives(1., 1.);
    set(17, &[b(tiny)]);
    set(14, &[0]);
    set(20, &[b(1.), b(1.)]);
    rejected(
        20,
        &[b(1.), b(1f32.next_down())],
        376,
        &[376],
        "recover",
        || orbit().distance_half_lives(1., 1f32.next_down()),
    );
    new(3, ortho);
    let frame = || Frame::new::<Focus>(ortho);
    let _ = frame().margin(0.).half_life(0.).limits(tiny, tiny);
    set(21, &[0]);
    set(14, &[0]);
    set(22, &[b(tiny), b(tiny)]);
    rejected(22, &[b(tiny), 0], 115, &[362, 115, 0], "frame max", || {
        frame().limits(tiny, 0.)
    });
    rejected(
        22,
        &[b(1.), b(1f32.next_down())],
        373,
        &[373],
        "frame limits",
        || frame().limits(1., 1f32.next_down()),
    );
    set(5, &[4]);
    let shake = || Shake::new::<Trauma>(Still(0), e, |t| t.0, 0);
    let _ = shake()
        .max_rotation(Vec3::ZERO)
        .max_translation(Vec3::ZERO)
        .frequency(tiny);
    set(24, &[0; 3]);
    set(25, &[0; 3]);
    set(26, &[b(tiny)]);
    for bad in [Vec3::new(0., -tiny, 0.), Vec3::new(0., 0., -tiny)] {
        rejected(24, &v(bad), 116, &[361, 116], "translation", || {
            shake().max_translation(bad)
        });
        rejected(25, &v(bad), 116, &[361, 216], "rotation", || {
            shake().max_rotation(bad)
        });
    }
    std::panic::set_hook(old)
}

// A caller can supply a Camera without ever calling Camera::new on this lens.
#[derive(Clone, Copy)]
struct FixedRig(Shot);
impl Rig for FixedRig {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.0
    }
    fn reframe(&self, _: &Read, _: &RigTick) -> Option<Camera> {
        Some(self.0.camera)
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(*self)
    }
}
fn at_x(x: f32) -> Shot {
    let pose = Pose {
        translation: Vec3::new(x, 0., 0.),
        ..Pose::IDENTITY
    };
    Shot::new(Camera::new(pose, Lens::orthographic(10.)), false, false)
}
#[derive(Clone)]
struct CountRig(f32, u32);
impl Rig for CountRig {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.1 += 1;
        at_x(self.0 + self.1 as f32)
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(self.clone())
    }
}

pub fn audit() {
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
    let mut run = |d: &mut Director, sim: &mut Sim, choices: &[u8], nodes: bool| {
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
    let mut place = |sim: &mut Sim, x: f32| {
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
    drop(w);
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
