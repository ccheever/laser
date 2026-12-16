// Preserve raw diagnostic bits here. The portable arithmetic oracle compares
// NaNs by class and keeps the sign of zero including min/max ties.
use crate::{ffi as k, m};
use std::hint::black_box;

pub fn check() {
    for a in [0., -0.0f32] {
        let (x, y) = black_box((a, -a));
        for (op, reference, actual) in [
            ("min", m::shader_fns::min(x, y), k::gm_min(x, y).unwrap()),
            ("max", m::shader_fns::max(x, y), k::gm_max(x, y).unwrap()),
        ] {
            assert_eq!(reference, 0.);
            assert_eq!(actual.to_bits(), reference.to_bits());
            println!(
                "tie {op} {:08x} {:08x} Rust {:08x} K {:08x}",
                x.to_bits(),
                y.to_bits(),
                reference.to_bits(),
                actual.to_bits()
            );
        }
    }
    let from = |w| f32::from_bits(black_box(w));
    let inf = from(0x7f800000);
    let above = from(0x3f800001);
    let tiny = from(0x80000001);
    let (x, y) = (from(0xc1000000), from(0x3eaaaaab));
    let s = from(0x7f800001);
    for (name, reference, actual) in [
        ("tan", m::tan(inf), k::gm_tan(inf).unwrap()),
        ("asin", m::asin(above), k::gm_asin(above).unwrap()),
        ("ln", m::ln(tiny), k::gm_ln(tiny).unwrap()),
        ("powf", m::powf(x, y), k::gm_powf(x, y).unwrap()),
        ("round", m::round(s), k::gm_round(s).unwrap()),
        ("atan2", m::atan2(s, 0.), k::gm_atan2(s, 0.).unwrap()),
    ] {
        println!(
            "nan {name} Rust {:08x} K {:08x}",
            reference.to_bits(),
            actual.to_bits()
        );
        assert!(reference.is_nan() && actual.is_nan());
    }
}
