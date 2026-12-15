use exact_game_3d::*;
use std::io::{self, Write};
include!("fit.rs");
include!("shaders.rs");
fn main() {
    strings();
    recording::plans();
    fits();
    let mut out = vec![];
    for x in [
        DEFAULT_HIGH_FILTER_RADIUS,
        MIN_FILTER_RADIUS,
        MAX_FILTER_RADIUS,
        HIGH_CASCADE_BLEND_FRAC,
    ] {
        out.extend(x.to_bits().to_le_bytes());
    }
    for q in [ShadowQuality::Standard, ShadowQuality::High] {
        for r in [
            0.0,
            0.5,
            2.5,
            6.0,
            7.0,
            f32::from_bits(1),
            -3.25,
            f32::INFINITY,
        ] {
            let s = Shadows::new().quality(q).filter_radius(r);
            for x in [s.quality as u32, r.to_bits(), cascade_room(&s).to_bits()] {
                out.extend(x.to_le_bytes());
            }
        }
    }
    let t = (-1.0e-6f32).to_bits();
    for bits in [
        t - 1,
        t,
        t + 1,
        0,
        f32::NAN.to_bits(),
        f32::NEG_INFINITY.to_bits(),
        f32::INFINITY.to_bits(),
    ] {
        let (tag, slack) = match classify(f32::from_bits(bits)) {
            Ok(s) => (1u32, s),
            Err(s) => (2u32, s),
        };
        for x in [bits, tag, slack.to_bits()] {
            out.extend(x.to_le_bytes());
        }
    }
    io::stdout().write_all(&out).unwrap();
}
