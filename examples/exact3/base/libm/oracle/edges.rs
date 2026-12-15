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
                // Third correction in rem_pio2. These adjacent pairs
                // lose 49 and 50 bits, or 50 and 49, before refinement.
                0x411375a867ad006d,
                0x411375a867ad006e,
                0x411375a867ad0070,
                0x411a817f1bf040a8,
                0x411a817f1bf040a9,
                0x41185b78ed289aa4,
                0x41185b78ed289aa5,
                0x413a5d8427e413c8,
                0x413a5d8427e41396,
                0x4012d97d00000000,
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
        ("pow", false) => {
            visit([0x7ff8000000001234, inf + 1, 0]);
            // y*log2(1.5) rounds to 1024 with a negative low term.
            for y in 0x409b5a288307f4a2..=0x409b5a288307f4a4 {
                visit([0x3ff8000000000000, y, 0]);
            }
        }
        ("log1p", false) => visit([0x4343109520000005, 0, 0]),
        ("pow", true) => {
            for y in [128.0, -150.0] {
                let exponent = bits(y / 1.5_f64.log2());
                for b in exponent - 1..=exponent + 1 {
                    visit([0x3fc00000, b, 0]);
                }
            }
            visit([0x3f7ffff7, 0xcd0c9090, 0]);
            visit([0x3f7ffff5, 0x4d0fed32, 0]);
        }
        ("fma", true) => visit([1, 0x4b800000, 3]),
        ("fma", false) => {
            visit([0, inf, 0x7ff8000000001234]);
            visit([0x40f86a0000000000, inf + 1, inf + 2]);
        }
        ("fmod", false) => visit([0x7ff8000000001234, inf + 1, 0]),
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
            visit([inf, inf - 1, 0]);
            visit([inf - 1, inf, 0]);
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
            // Halfway above 2. A zero addend limb must not generate a carry.
            visit([one + 1, one, one]);
            visit([one, one + 1, one]);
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

// Compare both sides of the high-word tests. A binary64 bucket spans 2^32
// consecutive bit patterns, so its last word matters as well as its first.
pub fn cutoffs(id: usize, visit: &mut dyn FnMut(Words)) {
    let single = id % 2 == 1;
    let name = NAMES[id & !1];
    let (sign, one, shift) = if single {
        (1u64 << 31, 0x3f800000u64, 0)
    } else {
        (1u64 << 63, 0x3ff0000000000000u64, 32)
    };
    let thresholds: &[u64] = match (name, single) {
        ("exp" | "expm1", true) => &[
            0x33000000, 0x39000000, 0x3eb17218, 0x3f851592, 0x4195b844, 0x42b17217, 0x42b17218,
            0x42cff1b5,
        ],
        ("exp" | "expm1", false) => &[
            0x3c900000, 0x3e300000, 0x3fd62e42, 0x3ff0a2b2, 0x4043687a, 0x40862e42, 0x40874910,
        ],
        ("exp2", false) => &[0x3c900000, 0x40900000, 0x4090cc00],
        ("exp2", true) => &[0x33000000, 0x43000000, 0x43160000],
        ("log1p", true) => &[0x33800000, 0x3ed413d0, 0x3e95f619, 0x4b800000],
        ("log1p", false) => &[0x3ca00000, 0x3fda827a, 0x3fd2bec4, 0x43400000],
        ("log" | "log10" | "log2", false) => &[0x3fe6a09e, 0x3ff6a09e],
        ("log" | "log10" | "log2", true) => &[0x3f3504f3, 0x3fb504f3],
        ("sin" | "cos" | "sincos" | "tan", false) => &[
            0x3e400000, 0x3e46a09e, 0x3e500000, 0x3fe59428, 0x3fe921fb, 0x3ff921fb, 0x4002d97c,
            0x400921fb, 0x400f6a7a, 0x4012d97c, 0x4015fdbc, 0x401921fb, 0x401c463b, 0x413921fb,
        ],
        ("asin" | "acos" | "atan", true) => &[
            0x32800000, 0x39800000, 0x3ee00000, 0x3f300000, 0x3f980000, 0x401c0000, 0x4c800000,
        ],
        ("asin" | "acos" | "atan", false) => &[0x3c600000, 0x3e500000, 0x3fef3333, 0x44100000],
        ("cbrt", false) => &[0x3ff00000, 0x4009b782, 0x401a202b],
        _ => &[],
    };
    for &h in thresholds {
        for x in [
            (h << shift) - 1,
            h << shift,
            (h << shift) + 1,
            ((h + 1) << shift) - 1,
            (h + 1) << shift,
        ] {
            for s in [0, sign] {
                visit([x | s, 0, 0]);
                if name == "sincos" {
                    visit([x | s, 1, 0]);
                }
            }
        }
    }
    if name == "atan2" || name == "hypot" {
        let gap = if single { 26 << 23 } else { 64 << 52 };
        for i in [one - gap - 1, one - gap, one - gap + 1, one - (gap >> 1)] {
            for s in [0, sign] {
                for t in [0, sign] {
                    visit([one | s, i | t, 0]);
                    visit([i | s, one | t, 0]);
                }
            }
        }
    }
    if name == "pow" {
        let edges = if single {
            [0x3f7ffff8, 0x3f800007, 0x3f9cc471, 0x3fddb3d7]
        } else {
            [0x3fefffff, 0x3ff00000, 0x3ff3988e, 0x3ffbb67a]
        };
        let powers = if single {
            [0x4b000000, 0x4d000000, 0x3fa00000]
        } else {
            [0x41e00000, 0x43f00000, 0x3ff40000]
        };
        for a in edges {
            for x in [
                (a << shift) - 1,
                a << shift,
                ((a + 1) << shift) - 1,
                (a + 1) << shift,
            ] {
                for b in powers {
                    for y in [
                        (b << shift) - 1,
                        b << shift,
                        ((b + 1) << shift) - 1,
                        (b + 1) << shift,
                    ] {
                        for s in [0, sign] {
                            visit([x, y | s, 0]);
                            visit([x | sign, y | s, 0]);
                        }
                    }
                }
            }
        }
    }
    if name == "cbrt" && !single {
        for x in [0x3ff143b6c42e94b2, one + 3, one + 6] {
            visit([x, 0, 0]);
            visit([x | sign, 0, 0]);
        }
    }
}
