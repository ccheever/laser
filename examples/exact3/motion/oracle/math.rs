use stock::math::*;

fn emit(x: f64) {
    for v in [x, exp(x), expm1(x), sin(x), cos(x), ln(x), sqrt(x)] {
        let bits = if v.is_nan() {
            f64::NAN.to_bits()
        } else {
            v.to_bits()
        };
        print!("{:016x}", bits.swap_bytes());
    }
    println!();
}

fn main() {
    assert_eq!(LIBM_PINNED_VERSION, "0.2.16");
    let src = include_str!("stock/motion/src/math.rs");
    let fixtures = src.split_once("fn kernels_route_to_libm()").unwrap().1;
    for line in fixtures.lines().filter(|s| s.contains("assert_eq!(")) {
        let arg = line.split('(').nth(2).unwrap().split(')').next().unwrap();
        emit(arg.parse().unwrap());
    }
    for x in [
        0.,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
        0.5,
        0.2,
        1.25,
        0.34657,
        0.8,
        39.0,
        5.0,
        712.,
        709.782712893384,
        745.1332191019411,
        std::f64::consts::PI,
        std::f64::consts::FRAC_PI_2,
        1e19,
        1e300,
    ] {
        for bits in [x.to_bits().wrapping_sub(1), x.to_bits(), x.to_bits() + 1] {
            emit(f64::from_bits(bits));
            emit(-f64::from_bits(bits));
        }
    }
    let mut seed = 0x83a66feae10505u64;
    for _ in 0..192 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        emit(f64::from_bits(seed));
        emit((seed as i64) as f64 / 1.25e16);
    }
}
