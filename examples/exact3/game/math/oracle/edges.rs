// Keep the packet streams stable. Visit each leaf explicitly, including c
// and d, which the packet format derives from the first two bit patterns.
use exact_game_math::{shader_fns as sh, Lerp};
include!(concat!(env!("O"), "/native/math.rs"));
use ffi as k;
#[allow(dead_code)]
mod packets {
    include!("cases.rs");
    pub fn check(src: [u32; 3]) {
        let want = reference(&src);
        let mut got = [0u32; 168];
        let n = super::k::gm_probe(&src, &mut got).unwrap();
        assert_eq!(n as usize, want.len());
        for (i, (&a, &b)) in got.iter().zip(&want).enumerate() {
            assert_eq!(a, b, "packet {src:x?} word {i}");
        }
    }
}

mod sampling {
    include!(concat!(env!("O"), "/sampling.rs"));
}
mod ramp {
    exact_game_math::shader_fns! {
        fn ramp_height(rise: f32, x: f32) -> f32 {
            if x <= 0.0f32 { return 0.0f32; }
            return rise * min(x, 1.0f32);
        }
    }
}

fn equal(a: f32, b: f32) {
    if a.is_nan() && b.is_nan() {
        return;
    }
    assert_eq!(a.to_bits(), b.to_bits());
}

fn main() {
    let track = exact_game_math::shader_text!(exact_game_math::mix::TEXT, sampling::TEXT);
    let mut pool = [0; 4096];
    let data = k::gm_shader_set(&mut pool).unwrap();
    for (s, t) in [
        (data.mix, exact_game_math::mix::TEXT),
        (data.sampling, sampling::TEXT),
        (data.pose, exact_game_math::mix::pose::TEXT),
        (data.ramp, ramp::TEXT),
        (data.track, track),
    ] {
        assert_eq!(&pool[s.start as usize..s.end as usize], t.as_bytes());
    }
    let mut short = [7; 4095];
    assert!(k::gm_shader_set(&mut short).is_err());
    assert_eq!(short, [7; 4095]);
    let all = [track, exact_game_math::mix::pose::TEXT, ramp::TEXT].concat();
    let mut out = String::from("const GM_TEXTURE_BYTES: Slice[u8]=b\"");
    for byte in all.bytes() {
        out.push_str(&format!("\\x{byte:02x}"));
    }
    out.push_str("\"\n");
    std::fs::write("assembly-bytes.lsrk", out).unwrap();

    let edges = std::hint::black_box([
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001, 0x3f000000,
        0x3f800000,
    ]);
    let mut count = 0;
    for x in edges {
        let a = f32::from_bits(x);
        let turn = k::gm_sin_cos(a).unwrap();
        let (s, c) = exact_game_math::sin_cos(a);
        equal(s, turn.sine);
        equal(c, turn.cosine);
        assert_eq!(sh::u32(a), k::gm_u32(a).unwrap());
        for y in edges {
            let b = f32::from_bits(y);
            equal(sh::min(a, b), k::gm_min(a, b).unwrap());
            equal(sh::max(a, b), k::gm_max(a, b).unwrap());
            equal(ramp::ramp_height(a, b), k::gm_ramp_height(a, b).unwrap());
            for flag in [false, true] {
                equal(sh::select(a, b, flag), k::gm_select(a, b, flag).unwrap());
            }
            for z in edges {
                let t = f32::from_bits(z);
                packets::check([x, y, z]);
                packets::check([x ^ 0x3fac31ce, y ^ 0x3e3779b9, z]);
                let mut left = [a];
                assert!(k::gm_array_f32(&mut left, &[b], t).unwrap());
                equal(a.lerp(b, t), left[0]);
                for curve in 0..5 {
                    equal(
                        sampling::exact_track_ease(curve, t),
                        k::gm_exact_track_ease(curve, t).unwrap(),
                    );
                    equal(
                        sampling::exact_track_fraction(1, 0, t, 0, 0, 0, 9, curve, true),
                        k::gm_exact_track_fraction(1, 0, t, 0, 0, 0, 9, curve, true).unwrap(),
                    );
                    equal(
                        sampling::exact_track_f32(a, b, t, curve),
                        k::gm_exact_track_f32(a, b, t, curve).unwrap(),
                    );
                    assert_eq!(
                        sampling::exact_track_colour(x, y, t, curve),
                        k::gm_exact_track_colour(x, y, t, curve).unwrap()
                    );
                }
                count += 1;
            }
        }
    }
    println!(
        "{count} float triples, {} packet comparisons, {} shader bytes",
        count * 2,
        all.len()
    );
}
