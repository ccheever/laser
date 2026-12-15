extern crate stock as exact_motion;
include!("cases.rs");

use stock::spring::{Keyframe, SpringSample};

fn bits(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

fn emit(op: u64, c: &SpringConfig, a: f64, v: f64, t: f64, x: f64, y: f64, tail: &[u64]) {
    for word in [
        op,
        bits(c.stiffness),
        bits(c.damping),
        bits(c.mass),
        bits(a),
        bits(v),
        bits(t),
        bits(x),
        bits(y),
        tail.len() as u64,
    ]
    .into_iter()
    .chain(tail.iter().copied())
    {
        print!("{:016x}", word.swap_bytes());
    }
    println!();
}

trait Capture {
    fn capture_sample(&self, a: f64, v: f64, t: f64) -> SpringSample;
    fn capture_validate(&self) -> Result<(), SpringError>;
    fn capture_settle_time(&self, a: f64, v: f64) -> f64;
}

impl Capture for SpringConfig {
    fn capture_sample(&self, a: f64, v: f64, t: f64) -> SpringSample {
        let s = self.sample(a, v, t);
        emit(
            0,
            self,
            a,
            v,
            t,
            s.displacement,
            s.velocity,
            &[s.at_rest() as u64],
        );
        s
    }
    fn capture_validate(&self) -> Result<(), SpringError> {
        let result = self.validate();
        let error = result.err();
        let code = match error {
            None => 0,
            Some(SpringError::NonFinite("stiffness")) => 1,
            Some(SpringError::NonFinite("damping")) => 2,
            Some(SpringError::NonFinite(_)) => 3,
            Some(SpringError::NonPositiveStiffness) => 4,
            Some(SpringError::NegativeDamping) => 5,
            Some(SpringError::NonPositiveMass) => 6,
            Some(SpringError::OutOfRange) => 7,
        };
        let text = error.map_or(String::new(), |e| e.to_string());
        let tail = text.bytes().map(u64::from).collect::<Vec<_>>();
        emit(
            1,
            self,
            0.,
            0.,
            0.,
            code as f64,
            self.is_finite() as u8 as f64,
            &tail,
        );
        result
    }
    fn capture_settle_time(&self, a: f64, v: f64) -> f64 {
        let t = self.settle_time(a, v);
        emit(2, self, a, v, 0., t, 0., &[]);
        t
    }
}

fn capture_frames(c: &SpringConfig, start: f64, v: f64, goal: f64) -> (f64, Vec<Keyframe>) {
    let (t, frames) = keyframes(c, start, v, goal);
    let tail = frames
        .iter()
        .flat_map(|f| [bits(f.offset), bits(f.value)])
        .collect::<Vec<_>>();
    emit(3, c, start, v, goal, t, 0., &tail);
    (t, frames)
}

fn main() {
    let mut seed = 5917u64;
    for c in [under(), critical(), over(), SpringConfig::default()] {
        for _ in 0..8 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            c.capture_sample((seed as i64) as f64 / 1e16, -1e8, seed as f64 / 1e19);
        }
        let (t, e) = c.easing();
        let stock::Easing::PiecewiseLinear(stops) = e else {
            panic!()
        };
        let tail = stops
            .iter()
            .flat_map(|s| [bits(s.input), bits(s.output)])
            .collect::<Vec<_>>();
        emit(4, &c, 0., 0., 0., t, 0., &tail);
    }
    run_cases();
}
