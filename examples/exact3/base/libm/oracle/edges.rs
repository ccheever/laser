// The generic sqrt, round, floor, ceil and trunc tests also call private
// generic helpers. Their f32/f64 inputs are included in main.rs::cases.
use super::{Words, NAMES};

// Probe adjacent IEEE words, including both sides of reduction branches.
pub fn boundaries(id: usize, visit: &mut dyn FnMut(Words)) {
    let single = id % 2 == 1;
    let name = NAMES[id & !1];
    let (p, sign, inf, one) = if single {
        (23, 1u64 << 31, 0x7f800000, 0x3f800000)
    } else {
        (52, 1u64 << 63, 0x7ff0000000000000, 0x3ff0000000000000)
    };
    let bits = |x: f64| {
        if single {
            (x as f32).to_bits() as u64
        } else {
            x.to_bits()
        }
    };
    // Audit counterexamples, both sides of the ratio cut, and powf's
    // large-exponent shortcut where platform powf and libm disagree.
    match (name, single) {
        ("atan2", true) => {
            for y in [0xcb7fffff, 0xcb800000, 0xcb800001] {
                visit([y, 0x3e800000, 0]);
            }
        }
        ("sin" | "cos" | "sincos" | "tan", true) => {
            for x in [0x5b934bde, 0x59f0d69d, 0x4d40c197, 0xcd40c197] {
                visit([x, 0, 0]);
                visit([x, 1, 0]);
            }
        }
        ("sin" | "cos" | "sincos" | "tan", false) => {
            for x in [
                0x42f938db8e9b7fcf,
                0x40f8ac3800000000,
                0xc0feca06315c6c15,
                0x7506ac5b262ca1ff,
                0xf506ac5b262ca1ff,
            ] {
                visit([x, 0, 0]);
                visit([x, 1, 0]);
            }
        }
        ("log1p", false) => visit([0x4343109520000005, 0, 0]),
        ("pow", true) => {
            visit([0x3f7ffff7, 0xcd0c9090, 0]);
            visit([0x3f7ffff5, 0x4d0fed32, 0]);
        }
        ("fma", true) => visit([1, 0x4b800000, 3]),
        ("fma", false) => {
            visit([0, inf, 0x7ff8000000001234]);
            visit([0x40f86a0000000000, inf + 1, inf + 2]);
        }
        ("fmod" | "pow", false) => visit([0x7ff8000000001234, inf + 1, 0]),
        ("hypot", true) => visit([inf + 1, inf + 2, 0]),
        _ => {}
    }
    let mut near = |v: u64| {
        for a in [v - 1, v, v + 1] {
            for x in [a, a | sign] {
                visit([x, 0, 0]);
                if name == "sincos" {
                    visit([x, 1, 0]);
                }
            }
        }
    };
    match name {
        "hypot" => {
            for e in if single { [67, 187] } else { [573, 1533] } {
                for x in [(e << p) - 1, e << p, (e << p) + 1] {
                    visit([x, x, 0]);
                    visit([x, x - 1, 0]);
                }
            }
            for d in [24, 25, 26, 63, 64, 65] {
                visit([one, one - (d << p), 0]);
            }
        }
        "fma" => {
            for a in [1, 2, 1 << p, one - 1, one, one + 1, one + 2, inf - 1] {
                for b in [1, one - (1 << p), one - 1, one, one + 1, inf - 1] {
                    let rounded = if single {
                        (f32::from_bits(a as u32) * f32::from_bits(b as u32)).to_bits() as u64
                    } else {
                        (f64::from_bits(a) * f64::from_bits(b)).to_bits()
                    };
                    for z in [rounded.saturating_sub(1), rounded, rounded + 1] {
                        visit([a, b, z | sign]);
                        visit([a | sign, b, z]);
                    }
                }
            }
        }
        "fmod" | "rem_euclid" | "atan2" => {
            for a in [0, 1, (1 << p) - 1, 1 << p, one, inf - 1, inf] {
                for b in [1, 3, 1 << p, one, one + 1, inf - 1, inf] {
                    for s in [0, sign] {
                        visit([a | s, b, 0]);
                        visit([a | s, b | sign, 0]);
                    }
                }
            }
        }
        "pow" => {
            for x in [one - 9, one - 1, one, one + 1, one + 8, bits(2.0)] {
                for y in [
                    0.5,
                    1.,
                    -1.,
                    3.,
                    128.,
                    -150.,
                    1024.,
                    -1075.,
                    134217728.,
                    2147483648.,
                    18446744073709551616.,
                ] {
                    for b in [bits(y) - 1, bits(y), bits(y) + 1] {
                        visit([x, b, 0]);
                        visit([x | sign, b, 0]);
                    }
                }
            }
        }
        "powi" => {
            for x in [0, sign, one, one | sign, inf, inf + 1, one + 1] {
                for n in [0, 1, -1, 2, -2, 3, -3, i32::MAX, i32::MIN] {
                    visit([x, n as u32 as u64, 0]);
                }
            }
        }
        "exp" | "expm1" | "exp2" => {
            for v in [
                0.5_f64, 1.5, 19., 20., 22., 23., 56., 57., 127., 128., 150., 1022., 1023., 1024.,
                1075.,
            ] {
                near(bits(v));
                near(bits(v * std::f64::consts::LN_2));
            }
            if name == "exp2" {
                let count = if single { 16 } else { 256 };
                for n in 1..=count {
                    near(bits(n as f64 / count as f64));
                }
            }
        }
        "sin" | "cos" | "sincos" | "tan" => {
            for i in 1..=10 {
                near(bits(i as f64 * std::f64::consts::FRAC_PI_4));
            }
            if single {
                for v in [
                    0x39800000, 0x3f490fda, 0x4016cbe3, 0x407b53d1, 0x40afeddf, 0x40e231d5,
                    0x4dc90fdb,
                ] {
                    near(v);
                }
            } else {
                for v in [
                    0x3e400000, 0x3e46a09e, 0x3e500000, 0x3fe921fc, 0x4002d97d, 0x400f6a7b,
                    0x4015fdbd, 0x401c463c, 0x413921fb,
                ] {
                    near(v << 32);
                }
            }
        }
        "asin" | "acos" | "atan" => {
            for x in [0.4375, 0.5, 0.6875, 0.975, 1., 1.1875, 2.4375] {
                near(bits(x));
            }
        }
        "log" | "log1p" | "log2" | "log10" => {
            for x in [
                std::f64::consts::FRAC_1_SQRT_2,
                std::f64::consts::SQRT_2,
                0.2928932188134525,
                0.4142135623730951,
            ] {
                near(bits(x));
            }
        }
        "floor" | "ceil" | "trunc" | "round" | "roundeven" => {
            for n in 0..=p {
                near(bits((1u64 << n) as f64 + 0.5));
            }
        }
        _ => {}
    }
}
