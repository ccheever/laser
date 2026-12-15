#![allow(dead_code)]
mod k {
    include!(env!("APP_BINDINGS"));
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize
    }
    fn text(&mut self, parts: &[&str]) -> String {
        let mut s = String::new();
        for _ in 0..self.next() % 9 {
            s.push_str(parts[self.next() % parts.len()]);
        }
        s
    }
}
use exact_data_seam::Value;
include!("adapter/wire.rs");
fn main() {
    let mut samples = 0;
    for i in -9000..=9000 {
        let a = (i as f64 / 100., -121.);
        let b = (37.3947, -122.0763);
        let expected = caltrain_math_oracle::distance(a, b);
        let actual = k::ct_distance(a.0, a.1, b.0, b.1).unwrap();
        assert_eq!(
            expected.to_bits(),
            actual.to_bits(),
            "portable distance {a:?} {b:?}"
        );
        samples += 1;
    }
    let mut rng = Rng(42);
    let mut count = 0;
    for i in 0..1_000_000 {
        let now = rng.next() as f64;
        let mut rows = vec![];
        for _ in 0..rng.next() % 5 {
            let at = match rng.next() % 9 {
                0 => Value::Unit,
                1 => Value::Number(f64::NAN),
                2 => Value::Number(now),
                3 => Value::Number(now + 1200000.),
                4 => Value::str("a\0\n"),
                5 => Value::Bool(true),
                _ => Value::Number(rng.next() as f64),
            };
            let mut row = vec![
                Value::Unit,
                Value::Bool(false),
                Value::str(""),
                Value::list(vec![]),
                at,
            ];
            if rng.next() % 3 == 0 {
                row.truncate(rng.next() % 5);
            }
            rows.push(match rng.next() % 4 {
                0 => Value::Unit,
                1 => Value::list(row),
                _ => Value::record(row),
            });
        }
        let board = if i % 2 == 0 {
            Value::list(rows)
        } else {
            Value::record(rows)
        };
        let mut b = vec![];
        encode(&board, &mut b);
        let expected = caltrain_data::map::train_progress(&board, now).unwrap_or(-1.);
        let actual = k::ct_progress_of(&b, now).unwrap();
        assert_eq!(
            expected.to_bits(),
            actual.to_bits(),
            "seed 42 case {i} {b:?} now={now}"
        );
        count += 1;
    }
    println!("matched {count} generated train boards and {samples} portable distances");
}
