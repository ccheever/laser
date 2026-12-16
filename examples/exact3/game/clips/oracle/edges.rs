// Change one parameter at a time. Compare results at run time, including
// signed zero. Arithmetic NaNs have no portable payload (R4).
use exact_game_clips::{curves, Interp, Key, Kind, Spring};
use exact_game_core::Tick;
use super::k;

fn same(a: f32, b: f32) {
    if !(a.is_nan() && b.is_nan()) {
        assert_eq!(a.to_bits(), b.to_bits(), "{a:?} != {b:?}");
    }
}

fn lanes(r: k::GcxValue, answer: Option<[f32; 4]>) {
    assert_eq!(r.ok, answer.is_some());
    if let Some(v) = answer {
        for (a, b) in v.into_iter().zip([r.x, r.y, r.z, r.w]) {
            same(a, b);
        }
    }
}

pub fn exercise() -> usize {
    let mut count = 0;
    let mut seed = 0xf17e5eedu32;
    for bits in [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc12345, 1, 0x80000001,
                 0x3f800000, 0xbf800000, 0x7f7fffff, 0xff7fffff].into_iter().chain((0..256).map(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    })) {
        let x = f32::from_bits(bits);
        for i in 0..15 {
            let mut values = [0.5; 12];
            let mut weights = [0.25, 0.25, 0.5];
            if i < 12 { values[i] = x; } else { weights[i - 12] = x; }
            let input: [_; 3] = std::array::from_fn(|j| (values[4*j..4*j+4].try_into().unwrap(), weights[j], false));
            for kind in [Kind::Colour, Kind::Rotation] {
                let answer = curves::blend(kind, &input);
                lanes(k::gcx_curve_blend(kind as u32, &values, &weights, &[0; 3], 0).unwrap(), answer);
                count += 1;
            }
        }
        for i in 0..16 {
            let mut v = [0.5; 16];
            v[i] = x;
            for kind in [Kind::Colour, Kind::Rotation] {
                for tag in [0, 1, 2] {
                    let interp = match tag {
                        0 => Interp::Step,
                        1 => Interp::Linear,
                        _ => Interp::Cubic { out: v[8..12].try_into().unwrap(), into: v[12..].try_into().unwrap() },
                    };
                    let keys = [
                        Key { tick: 0, value: v[..4].try_into().unwrap(), interp },
                        Key { tick: 3, value: v[4..8].try_into().unwrap(), interp: Interp::Step },
                    ];
                    let pos = 65537;
                    let (sample, step) = curves::sample(kind, 2, |j| keys[j], pos).unwrap();
                    let r = k::gcx_interpolate(kind as u32, tag, 0, 3, pos, &v, false).unwrap();
                    assert_eq!(step, r.steps);
                    lanes(r, Some(sample));
                    count += 1;
                }
            }
        }
        for i in 0..9 {
            let mut a = [1., 2., -1., 0.25, 4., 1., 1., 0.75, 3.];
            a[i] = x;
            let [value, velocity, target, phase, stiffness, damping, mass, now, goal] = a;
            let mut s = Spring { value, velocity, target, start: Tick(1), phase, stiffness, damping, mass };
            let mut row = k::GcxSpring { value, velocity, target, start: 1, phase, stiffness, damping, mass };
            let accepted = s.check(60).is_ok();
            assert_eq!(k::gcx_check(&row, 60).unwrap() == 0, accepted);
            let r = k::gcx_at(&row, 5, now, 60).unwrap();
            let status = k::gcx_retarget(&mut row, 5, now, goal, 60).unwrap();
            assert_eq!(status, r.status);
            assert_eq!(r.status == 0, accepted && now.is_finite());
            if r.status == 0 {
                s.retarget(Tick(5), now, goal, 60);
                same(s.value, r.value);
                same(s.velocity, r.velocity);
                same(s.value, row.value);
                same(s.velocity, row.velocity);
                same(s.target, row.target);
                same(s.phase, row.phase);
                assert_eq!(s.start.0, row.start);
            }
            count += 1;
        }
    }
    count
}
