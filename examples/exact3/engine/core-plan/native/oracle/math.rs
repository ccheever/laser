// exact-motion pins libm. The platform comparison is informational only.
#[allow(dead_code)]
mod k {
    include!("native/native.rs");
}

fn same(x: f64, y: f64) -> bool {
    x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan()
}
fn rank(x: f64) -> u64 {
    let v = x.to_bits();
    if x.is_sign_negative() {
        !v
    } else {
        v | 1 << 63
    }
}
fn main() {
    let mut samples = vec![
        0.,
        -0.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::from_bits(1),
        709.78,
        710.,
        -745.,
        -746.,
        std::f64::consts::PI,
        std::f64::consts::FRAC_PI_2,
    ];
    let mut state = 0x6a09e667f3bcc909u64;
    for i in 0..100_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        samples.push(if i % 2 == 0 {
            f64::from_bits(state)
        } else {
            (state as i64 as f64) * 1e-16
        });
    }
    type K = fn(u64) -> Result<u64, k::LaserError>;
    type F = fn(f64) -> f64;
    let functions: [(&str, K, F, F); 4] = [
        ("exp", k::base_exp, libm::exp, f64::exp),
        ("expm1", k::base_expm1, libm::expm1, f64::exp_m1),
        ("sin", k::base_sin, libm::sin, f64::sin),
        ("cos", k::base_cos, libm::cos, f64::cos),
    ];
    let mut total = 0;
    for (name, kernel, reference, platform) in functions {
        let (mut different, mut max_ulp) = (0, 0);
        for &v in &samples {
            let got = f64::from_bits(kernel(v.to_bits()).unwrap());
            let expected = reference(v);
            assert!(
                same(got, expected),
                "{name}({:x}) {got:?} != {expected:?}",
                v.to_bits()
            );
            let host = platform(v);
            if !same(got, host) {
                different += 1;
                max_ulp = max_ulp.max(rank(got).abs_diff(rank(host)));
            }
            total += 1;
        }
        println!("{name} {} {different} {max_ulp}", samples.len());
    }
    println!("{total}/{total} passed");
}
