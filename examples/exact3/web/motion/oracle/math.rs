// The pinned dependency is the oracle. Measure the platform separately.
include!(env!("BINDINGS"));
use std::hint::black_box;

fn bits(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn rank(x: f64) -> u64 {
    let v = bits(x);
    if v >> 63 == 0 {
        v | 1 << 63
    } else {
        !v
    }
}
fn main() {
    let names = [
        "sin_cos.sin",
        "sin_cos.cos",
        "tan",
        "atan2",
        "hypot",
        "exp",
        "expm1",
        "log",
        "pow",
        "cbrt",
    ];
    let mut stats = [(0usize, 0usize, 0u64, 0usize); 10];
    let mut sample = |x: f64, y: f64| {
        let x = black_box(x);
        let y = black_box(y);
        let (s, c) = libm::sincos(x);
        let (ps, pc) = x.sin_cos();
        let rust = [
            s,
            c,
            libm::tan(x),
            libm::atan2(y, x),
            libm::hypot(x, y),
            libm::exp(x),
            libm::expm1(x),
            libm::log(x),
            libm::pow(x, y),
            libm::cbrt(x),
        ];
        let platform = [
            ps,
            pc,
            x.tan(),
            y.atan2(x),
            x.hypot(y),
            x.exp(),
            x.exp_m1(),
            x.ln(),
            x.powf(y),
            x.cbrt(),
        ];
        let a = x.to_bits();
        let b = y.to_bits();
        let k = [
            motion_math_sin(x).unwrap(),
            motion_math_cos(x).unwrap(),
            f64::from_bits(base_tan(a).unwrap()),
            f64::from_bits(base_atan2(b, a).unwrap()),
            f64::from_bits(base_hypot(a, b).unwrap()),
            motion_math_exp(x).unwrap(),
            motion_math_expm1(x).unwrap(),
            f64::from_bits(base_log(a).unwrap()),
            f64::from_bits(base_pow(a, b).unwrap()),
            f64::from_bits(base_cbrt(a).unwrap()),
        ];
        for i in 0..names.len() {
            assert_eq!(
                bits(k[i]),
                bits(rust[i]),
                "{}({a:016x}, {b:016x})",
                names[i]
            );
            let (total, diff, max, classes) = &mut stats[i];
            *total += 1;
            if bits(rust[i]) != bits(platform[i]) {
                *diff += 1;
                if rust[i].is_finite() && platform[i].is_finite() {
                    *max = (*max).max(rank(rust[i]).abs_diff(rank(platform[i])));
                } else {
                    *classes += 1;
                }
            }
        }
    };
    let edge = [
        0.,
        -0.,
        1.,
        -1.,
        -1e15,
        1e15,
        0.37123456789,
        f64::from_bits(0x3fd7c24ea20edd40),
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        std::f64::consts::FRAC_PI_4,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for x in edge {
        for y in edge {
            sample(x, y)
        }
    }
    let mut seed = 0x3238386065u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..50000 {
        sample(f64::from_bits(next()), f64::from_bits(next()));
        sample(next() as i64 as f64 / 1e17, next() as i64 as f64 / 1e18);
    }
    for (name, (total, diff, max, classes)) in names.into_iter().zip(stats) {
        println!("{name} {total} {diff} {max} {classes}");
    }
}
