// In gesture code Rust takes the pan tangent, one distance comparison
// and a rotation pair from the platform. Only libm supplies vector answers.
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
fn value(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn rank(x: u64) -> u64 {
    if x >> 63 != 0 {
        !x
    } else {
        x | (1 << 63)
    }
}
fn main() {
    let mut diffs = [0; 4];
    let mut max = [0; 4];
    let mut classes = [0; 4];
    let mut sample = |x: f64, y: f64, angle: f64| {
        let (sin, cos) = std::hint::black_box(x).sin_cos();
        let actual = [sin, cos, x.hypot(y), angle.tan()];
        let expected = [
            libm::sin(x),
            libm::cos(x),
            libm::hypot(x, y),
            libm::tan(angle),
        ];
        for i in 0..4 {
            let a = value(actual[i]);
            let b = value(expected[i]);
            if a != b {
                diffs[i] += 1;
                if actual[i].is_finite() && expected[i].is_finite() {
                    max[i] = max[i].max(rank(a).abs_diff(rank(b)));
                } else {
                    classes[i] += 1;
                }
            }
        }
        for n in [x, y, angle].into_iter().chain(expected) {
            print!("{:016x}", value(n).swap_bytes());
        }
        println!();
    };
    let mut seed = 0x1215_0420_0023u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let near = [
        0.,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        0.6744,
        FRAC_PI_4,
        1.,
        FRAC_PI_2,
        PI,
        1e-150,
        1e300,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(0x3fe921fbffffffff),
    ];
    for &x in &near {
        for &y in &near {
            for bits in [x.to_bits().saturating_sub(1), x.to_bits(), x.to_bits() + 1] {
                let v = f64::from_bits(bits);
                let a = if v > 0. && v < FRAC_PI_2 {
                    v
                } else {
                    FRAC_PI_2.next_down()
                };
                sample(v, y, a);
                sample(-v, -y, a);
            }
        }
    }
    for i in 0..4096 {
        let (x, y) = if i % 2 == 0 {
            (f64::from_bits(next()), f64::from_bits(next()))
        } else {
            (next() as i64 as f64 / 1e18, next() as i64 as f64 / 1e18)
        };
        sample(
            x,
            y,
            (next() >> 12) as f64 * (FRAC_PI_2 / (1u64 << 52) as f64),
        );
    }
    print!("PLATFORM");
    for ((d, m), c) in diffs.into_iter().zip(max).zip(classes) {
        print!(" {d} {m} {c}");
    }
    println!();
}
