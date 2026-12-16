// Feed every float argument independently. Include intermediates whose
// arithmetic can produce a NaN and compare all non-NaNs as words.
fn compare_floats(seed: &mut Seed, i: usize) {
    use exact_game_core::{Curve, Phase, Tick, Track};
    let special = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc01234, 1, 0x80000001, 0x3f000000,
    ];
    let mut word = |n: usize| {
        f32::from_bits(if i < 512 {
            special[(i >> (3 * n)) & 7]
        } else {
            seed.next()
        })
    };
    let (a, b, t) = (word(0), word(1), word(2));
    let curve = [
        Curve::Linear,
        Curve::EaseIn,
        Curve::EaseOut,
        Curve::EaseInOut,
        Curve::Step,
    ][i % 5];
    let same = |what: &str, want: f32, got: f32| {
        assert!(
            want.to_bits() == got.to_bits() || want.is_nan() && got.is_nan(),
            "{what} {i} {curve:?} {:08x} {:08x} {:08x} expected {:08x} got {:08x}",
            a.to_bits(),
            b.to_bits(),
            t.to_bits(),
            want.to_bits(),
            got.to_bits()
        );
    };
    same(
        "ease",
        curve.ease(t),
        gc::gc_sampling_exact_track_ease(curve as u32, t).unwrap(),
    );
    let track = Track {
        value: a,
        target: b,
        start: Tick(0),
        phase: Phase::from_bits(seed.next() as u16),
        ticks: 4,
        curve,
    };
    // Avoid the debug fixed-point overflow path here. The panic oracle
    // exercises it separately with a positive elapsed tick.
    let tick = Tick(if t >= 281474976710656.0 {
        0
    } else {
        (i % 6) as u64
    });
    for precise in [false, true] {
        let want = if precise {
            track.at_fraction(tick, t)
        } else {
            track.at(tick, t)
        };
        let request = gc::gc_looks_sample_request(
            0,
            tick.0,
            track.phase.bits() as u32,
            4,
            curve as u32,
            t,
            precise,
            0,
        )
        .unwrap();
        let got = match request.action {
            0 => a,
            1 => b,
            2 => {
                let mut out = [a];
                assert!(gc::gc_looks_mix(
                    0,
                    &mut out,
                    &[b],
                    &mut [],
                    &[],
                    f32::from_bits(request.weight)
                )
                .unwrap());
                out[0]
            }
            _ => panic!("unexpected refusal at {i}: {track:?} {tick:?} {t:?}"),
        };
        same(if precise { "at_fraction" } else { "at" }, want, got);
    }
}

fn compare_dispatch(seed: &mut Seed, i: usize) {
    use exact_game_core::{
        math::{Lerp, Pose, Quat, Vec3},
        Curve, Phase, Tick, Track,
    };
    let mut field = || f32::from_bits(seed.next());
    let mut pose = || Pose {
        translation: Vec3::new(field(), field(), field()),
        rotation: Quat {
            x: field(),
            y: field(),
            z: field(),
            w: field(),
        },
        scale: Vec3::new(field(), field(), field()),
    };
    let (a, b) = (pose(), pose());
    let t = if i % 2 == 0 {
        field()
    } else {
        seed.next() as f32 / u32::MAX as f32
    };
    let pack = |p: Pose| {
        let v = p.translation;
        let q = p.rotation;
        let s = p.scale;
        [v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z]
    };
    let mut dst = pack(a);
    let src = pack(b);
    let want = pack(a.lerp(b, t));
    let same = |x: f32, y: f32| x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan();
    let mut q = [dst[3], dst[4], dst[5], dst[6]];
    assert!(gc::gc_looks_mix(2, &mut q, &src[3..7], &mut [], &[], t).unwrap());
    assert!(gc::gc_looks_mix(3, &mut dst, &src, &mut [], &[], t).unwrap());
    assert!(
        dst.into_iter().zip(want).all(|(x, y)| same(x, y)),
        "pose {i} {dst:?} {want:?}"
    );
    assert!(q
        .into_iter()
        .zip(want[3..7].iter().copied())
        .all(|(x, y)| same(x, y)));
    let mut x = seed.next().to_le_bytes();
    let y = seed.next().to_le_bytes();
    let bytes = x.lerp(y, t);
    assert!(gc::gc_looks_mix(1, &mut [], &[], &mut x, &y, t).unwrap());
    assert_eq!(x, bytes);
    let tracks = [0, 1].map(|j| Track {
        value: 0.0,
        target: 1.0,
        curve: Curve::Linear,
        start: Tick(if i % 4 == j {
            u64::MAX - seed.next() as u64
        } else {
            seed.next() as u64
        }),
        ticks: seed.next(),
        phase: Phase::from_bits(seed.next() as u16),
    });
    let wire = tracks.map(|r| gc::GcLookTrack {
        start: r.start.0,
        ticks: r.ticks,
        phase: r.phase.bits() as u32,
    });
    let end = gc::gc_looks_until(true, 1, &wire).unwrap();
    let latest = tracks[0]
        .deadline()
        .zip(tracks[1].deadline())
        .map(|(a, b)| a.max(b).0);
    assert_eq!(end.status, latest.is_some() as u32);
    assert_eq!(end.tick, latest.unwrap_or(0));
}
