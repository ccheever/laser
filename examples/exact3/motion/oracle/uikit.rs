extern crate stock as exact_motion;
include!("cases.rs");

mod uikit {
    use rust::{Branch, Resolved, UikitError};
    use stock::{uikit as rust, SpringConfig, SpringSample};

    fn record(op: u64, args: &[f64], answer: &[f64]) {
        let mut row = [0u64; 16];
        row[0] = op;
        for (d, s) in row[1..8].iter_mut().zip(args) {
            *d = s.to_bits();
        }
        for (d, x) in row[8..].iter_mut().zip(answer) {
            *d = if x.is_nan() {
                f64::NAN.to_bits()
            } else {
                x.to_bits()
            };
        }
        for n in row {
            print!("{:016x}", n.swap_bytes());
        }
        println!();
    }
    fn resolved(
        op: u64,
        d: f64,
        z: f64,
        v: f64,
        answer: Result<Resolved, UikitError>,
    ) -> Result<Resolved, UikitError> {
        use UikitError::*;
        match answer {
            Err(e) => {
                let code = match e {
                    NonFinite => 1,
                    Duration => 2,
                    Ratio => 3,
                    Bounce => 4,
                    NoRoot => 5,
                    EndTooLate => 6,
                    Coefficients(_) => panic!("unrecorded coefficient diagnostic {e:?}"),
                };
                record(op, &[d, z, v], &[code as f64]);
            }
            Ok(r) => record(
                op,
                &[d, z, v],
                &[
                    0.,
                    r.config.stiffness,
                    r.config.damping,
                    r.config.mass,
                    r.velocity,
                    r.end.unwrap_or(0.),
                    r.end.map_or(u32::MAX, |_| 4) as f64,
                    r.branch as u8 as f64,
                ],
            ),
        }
        answer
    }
    pub fn duration(d: f64, z: f64, v: f64) -> Result<Resolved, UikitError> {
        resolved(0, d, z, v, rust::duration(d, z, v))
    }
    pub fn bounce(d: f64, z: f64, v: f64) -> Result<Resolved, UikitError> {
        resolved(1, d, z, v, rust::bounce(d, z, v))
    }
    pub fn response(d: f64, z: f64, v: f64) -> Result<Resolved, UikitError> {
        resolved(2, d, z, v, rust::response(d, z, v))
    }
    pub fn sample(c: &SpringConfig, branch: Branch, a: f64, v: f64, t: f64) -> SpringSample {
        let r = rust::sample(c, branch, a, v, t);
        record(
            3,
            &[c.stiffness, c.damping, c.mass, branch as u8 as f64, a, v, t],
            &[r.displacement, r.velocity],
        );
        r
    }
    pub fn critical_settle(w: f64, v: f64) -> f64 {
        let r = rust::critical_settle(w, v);
        record(4, &[w, v], &[r]);
        r
    }
    pub fn core_animation_settle(c: &SpringConfig, v: f64) -> f64 {
        let r = rust::core_animation_settle(c, v);
        record(5, &[c.stiffness, c.damping, c.mass, v], &[r]);
        r
    }
    pub fn duration_w(z: f64, u: f64) -> f64 {
        let r = rust::duration_w(z, u);
        record(6, &[z, u], &[r]);
        r
    }
    pub fn in_band(z: f64, u: f64) -> bool {
        let r = rust::in_band(z, u);
        record(7, &[z, u], &[r as u8 as f64]);
        r
    }
    pub fn is_root(w: f64, z: f64, u: f64) -> bool {
        let r = rust::is_root(w, z, u);
        record(8, &[w, z, u], &[r as u8 as f64]);
        record(9, &[w, z, u], &[rust::residual(w, z, u)]);
        r
    }
}

fn main() {
    let mut seed = 173u32;
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let z = seed as f64 / u32::MAX as f64;
        let v = (seed as i32) as f64 / 1e8;
        let _ = uikit::duration(0.4, z, v);
        let _ = uikit::response(0.4, z, v);
        let _ = uikit::bounce(0.4, z * 2. - 1., v);
        uikit::in_band(z, v);
        uikit::is_root(uikit::duration_w(z, v), z, v);
    }
    run_cases();
}
