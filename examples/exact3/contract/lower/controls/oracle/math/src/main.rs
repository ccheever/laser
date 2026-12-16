include!("controls.rs");

fn equal(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn ordered(x: f64) -> u64 {
    let b = x.to_bits();
    if x.is_sign_negative() {
        !b
    } else {
        b | (1 << 63)
    }
}
fn main() {
    let mut cases = vec![
        0.,
        -0.,
        1.,
        -1.,
        0.5,
        -0.5,
        2.,
        std::f64::consts::PI,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -746.,
        -745.,
        -709.,
        709.,
        710.,
    ];
    let mut seed = 0x5ca1ab1eu64;
    for _ in 0..8192 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push(f64::from_bits(seed));
        cases.push(((seed >> 32) as f64 / 2147483648. - 1.) * 750.);
    }
    macro_rules! compare {
        ($entry:ident,$ref:ident,$platform:ident) => {{
            let mut different = 0;
            let mut max_ulps = 0;
            for &x in &cases {
                let k = ffi::$entry(x).unwrap();
                let oracle = libm::$ref(x);
                assert!(
                    equal(k, oracle),
                    "{}({:016x}): K={:016x} libm={:016x}",
                    stringify!($entry),
                    x.to_bits(),
                    k.to_bits(),
                    oracle.to_bits()
                );
                let host = x.$platform();
                if !equal(k, host) {
                    different += 1;
                    max_ulps = max_ulps.max(ordered(k).abs_diff(ordered(host)));
                }
            }
            println!(
                "{} {} {} {}",
                stringify!($entry),
                cases.len(),
                different,
                max_ulps
            );
        }};
    }
    compare!(motion_math_exp, exp, exp);
    compare!(motion_math_expm1, expm1, exp_m1);
    compare!(motion_math_ln, log, ln);
    compare!(motion_math_sin, sin, sin);
    compare!(motion_math_cos, cos, cos);
    compare!(motion_math_sqrt, sqrt, sqrt);
}
