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
            2 => gc::gc_sampling_exact_lerp(a, b, f32::from_bits(request.weight)).unwrap(),
            _ => panic!("unexpected refusal at {i}: {track:?} {tick:?} {t:?}"),
        };
        same(if precise { "at_fraction" } else { "at" }, want, got);
    }
}
