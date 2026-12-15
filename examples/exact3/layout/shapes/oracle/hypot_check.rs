// Independent libm expected values. Host comparisons are measurements only.
use super::{k, POLYGONS};
use std::hint::black_box;

#[derive(Default)]
struct Counts {
    total: usize,
    different: usize,
    largest: u64,
}
fn same_bits(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
}
impl Counts {
    fn check(&mut self, got: u64, expected: f64, host: f64) {
        let got = f64::from_bits(got);
        assert!(same_bits(got, expected), "K {got:?}, libm {expected:?}");
        self.total += 1;
        if !same_bits(expected, host) {
            self.different += 1;
            self.largest = self
                .largest
                .max(expected.to_bits().abs_diff(host.to_bits()));
        }
    }
    fn report(&self, name: &str) {
        println!(
            "math {name} {} inputs, {} different, {} max ulp",
            self.total, self.different, self.largest
        );
    }
    fn hypot(&mut self, x: f64, y: f64) {
        self.check(
            k::base_hypot(x.to_bits(), y.to_bits()).unwrap(),
            libm::hypot(x, y),
            black_box(x).hypot(black_box(y)),
        );
    }
    fn sqrt(&mut self, x: f64) {
        self.check(
            k::base_sqrt(x.to_bits()).unwrap(),
            libm::sqrt(x),
            black_box(x).sqrt(),
        );
    }
}
fn mix(i: u64) -> u64 {
    let mut z = i.wrapping_mul(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
pub fn run() {
    let mut audit = Counts::default();
    for &(_, _, _, _, _, p) in POLYGONS {
        for i in 0..p.len() {
            let (x, y) = p[i];
            let (u, v) = p[(i + 1) % p.len()];
            if v == y {
                continue;
            }
            let slope = (u - x) as f64 / (v - y) as f64;
            for s in [slope, -slope] {
                audit.hypot(s, 1.0);
            }
        }
    }
    audit.report("hypot_audit");
    let mut slopes = Counts::default();
    let mut rational = Counts::default();
    let mut finite = Counts::default();
    let mut sqrt = Counts::default();
    let mut pairs = Counts::default();
    for i in 1..=3_000_000 {
        let z = mix(i);
        slopes.hypot((z as i32) as f64 / ((z >> 32).max(1) as f64), 1.0);
        rational.hypot(
            (((z as u32) % 400001) as f64 - 200000.) / (((z >> 32) % 200000 + 1) as f64),
            1.0,
        );
        let x = f64::from_bits(z % 0x7ff0000000000000);
        finite.hypot(x, 1.);
        sqrt.sqrt(x);
        if i <= 100000 {
            let y = mix(i + 3_000_000);
            pairs.hypot(f64::from_bits(z), f64::from_bits(y));
        }
    }
    for x in [
        0.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
    ] {
        sqrt.sqrt(x);
        for y in [1., 0., -0., x, f64::NAN, f64::INFINITY] {
            pairs.hypot(x, y);
        }
    }
    slopes.report("hypot_seeded");
    rational.report("hypot_rational");
    finite.report("hypot_finite");
    pairs.report("hypot_pairs");
    sqrt.report("sqrt");
}
