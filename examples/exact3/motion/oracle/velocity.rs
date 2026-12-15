// Compile the original integration module unchanged against a recording
// tracker. All results, including post-operation probes, come from stock.
extern crate self as exact_motion;
pub use stock::*;

#[path = "engine.rs"]
mod engine_cases;

pub struct VelocityTracker(stock::VelocityTracker);

fn canon(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

impl VelocityTracker {
    fn record(&self, op: u64, t: f64, v: Value, now: f64) -> Value {
        let got = self.0.estimate(now);
        assert_eq!((got.z.to_bits(), got.w.to_bits(), got.oklab), (0, 0, false));
        println!(
            "VECTOR {op} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x}",
            t.to_bits(),
            v.x.to_bits(),
            v.y.to_bits(),
            v.z.to_bits(),
            v.w.to_bits(),
            now.to_bits(),
            canon(got.x),
            canon(got.y)
        );
        got
    }
    pub fn new() -> Self {
        let v = Self(stock::VelocityTracker::new());
        v.record(0, 0., Value::ZERO, 0.);
        v
    }
    fn reset(&mut self) {
        self.0.reset();
        self.record(1, 0., Value::ZERO, 0.);
    }
    pub fn push(&mut self, t: f64, v: Value) {
        self.0.push(t, v);
        self.record(2, t, v, t);
    }
    pub fn estimate(&self, now: f64) -> Value {
        self.record(3, 0., Value::ZERO, now)
    }
}

#[test]
fn boundaries_and_seeded_updates() {
    let mut r = VelocityTracker::new();
    r.push(-0., Value::new(1., -1.));
    r.push(0.02, Value::new(2., 3.));
    r.push(0.02, Value::new(-4., 3.));
    r.push(0.01, Value::new(100., 5.));
    r.push(f64::NAN, Value::scalar(100.));
    r.push(f64::INFINITY, Value::scalar(100.));
    for i in 0..4 {
        let mut v = [42.; 4];
        v[i] = f64::NEG_INFINITY;
        r.push(0.03, Value::four(v[0], v[1], v[2], v[3]));
    }
    for now in [-0.2, -0., 0.1, 0.12, f64::NAN, f64::INFINITY] {
        r.estimate(now);
    }
    r.reset();
    r.push(0., Value::scalar(1.));
    r.push(f64::from_bits(1), Value::scalar(2.));
    r.estimate(0.1);
    r.reset();
    let mut seed = 0x9380_75cd_u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as i32) as f64 / 65536.
    };
    for i in 0..64 {
        let time = i as f64 / 1000.;
        r.push(time, Value::new(draw(), draw()));
        if i % 7 == 0 {
            r.push(time, Value::new(draw(), draw()));
        }
        r.estimate(time + 0.08);
    }
    r.reset();
    r.estimate(0.064);
}
