use stock::path::{arity, PathCommand, PathValue};
include!("path_cases.rs");

fn number(x: f64) {
    let f = if x.is_nan() { f64::NAN } else { x };
    print!("{:016x}", f.to_bits().swap_bytes());
}
fn record(a: &PathValue, b: &PathValue, t: f64) {
    let matched = a.interpolable(b);
    let c = if matched { a.lerp(b, t) } else { a.clone() };
    let text = c.to_d();
    print!(
        "{:02x}{:02x}{:02x}{:02x}{:08x}",
        a.0.len(),
        b.0.len(),
        matched as u8,
        c.is_finite() as u8,
        (text.len() as u32).swap_bytes()
    );
    number(t);
    for p in [a, b, &c] {
        for row in &p.0 {
            print!("{:02x}{:02x}", row.verb, arity(row.verb).unwrap_or(255));
            for arg in row.args {
                number(arg);
            }
        }
    }
    for b in text.bytes() {
        print!("{b:02x}");
    }
    println!();
}

trait Capture {
    fn capture_match(&self, b: &PathValue) -> bool;
    fn capture_lerp(&self, b: &PathValue, t: f64) -> PathValue;
}
impl Capture for PathValue {
    fn capture_match(&self, b: &PathValue) -> bool {
        record(self, b, 0.);
        self.interpolable(b)
    }
    fn capture_lerp(&self, b: &PathValue, t: f64) -> PathValue {
        record(self, b, t);
        self.lerp(b, t)
    }
}

fn main() {
    tests::run_cases();
    let mut state = 0x16e0a14422u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 32) as i32) as f64 / 1000.0
    };
    let empty = PathValue::default();
    record(&empty, &empty, 1.);
    for verb in 0..=255 {
        let a = PathValue(vec![PathCommand {
            verb,
            args: std::array::from_fn(|_| next()),
        }]);
        let b = PathValue(vec![PathCommand {
            verb,
            args: std::array::from_fn(|_| next()),
        }]);
        record(&a, &b, next() / 1000000.);
    }
    for verb in *b"MLHVCSQTAZ" {
        let a = PathValue(vec![PathCommand {
            verb,
            args: [-0., 0., 1e-20, 0., 1., 1e32, 1.],
        }]);
        let b = PathValue(vec![PathCommand {
            verb,
            args: [1., 0., 1e-22, -2., 0., 100., -4.],
        }]);
        for t in [-1., 0., 0.49999999999999994, 0.5, 0.75, 2., f64::NAN] {
            record(&a, &b, t);
        }
        let mut bad = b.clone();
        bad.0[0].verb = 0;
        record(&a, &bad, 0.);
        bad.0[0].args[6] = f64::INFINITY;
        record(&bad, &a, 0.);
    }
}
