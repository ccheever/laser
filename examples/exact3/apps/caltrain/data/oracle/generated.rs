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
fn unicode() -> usize {
    let mut count = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let cp = u32::from(ch);
        assert_eq!(
            k::base_whitespace(cp).unwrap(),
            ch.is_whitespace(),
            "U+{cp:04X}"
        );
        let mut src = [0; 4];
        let mut dst = [0; 16];
        let input = ch.encode_utf8(&mut src).as_bytes();
        for (upper, expected) in [
            (false, ch.to_lowercase().collect::<String>()),
            (true, ch.to_uppercase().collect::<String>()),
        ] {
            let n = k::base_case(input, upper, &mut dst).unwrap();
            assert_eq!(
                &dst[..usize::try_from(n).unwrap()],
                expected.as_bytes(),
                "U+{cp:04X} upper={upper}"
            );
        }
        count += 1;
    }
    count
}
fn main() {
    let scalars = unicode();
    let mut samples = 0;
    let queries = queries();
    for i in -9000..=9000 {
        let a = (i as f64 / 100., -121.);
        let b = (37.3947, -122.0763);
        let expected = caltrain_math_oracle::distance(a, b);
        let actual = k::ct_distance(a.0, a.1, b.0, b.1).unwrap();
        assert_eq!(
            expected.to_bits(),
            if expected.is_nan() && actual.is_nan() {
                expected.to_bits()
            } else {
                actual.to_bits()
            },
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
            if expected.is_nan() && actual.is_nan() {
                expected.to_bits()
            } else {
                actual.to_bits()
            },
            "seed 42 case {i} {b:?} now={now}"
        );
        count += 1;
    }
    println!("matched {count} generated train boards and {samples} portable distances and {queries} generated queries and {scalars} Unicode scalars");
}

fn queries() -> usize {
    use exact_data_seam::{DataError, DataSource};
    let mut rng = Rng(177);
    let mut reply = [0; 16384];
    let mut count = 0;
    for i in 0..1_000_000 {
        let src = [
            "stations",
            "station",
            "nearest",
            "search",
            "unknown",
            "defaultLocation",
            "board",
            "nextTrains",
        ][rng.next() % 8];
        let mut args = Vec::new();
        for _ in 0..rng.next() % 5 {
            let item = match rng.next() % 12 {
                0 => Value::Unit,
                1 => Value::Bool(true),
                2 => Value::Number(f64::NAN),
                3 => Value::Number(f64::INFINITY),
                4 => Value::Number(-0.),
                5 => Value::Number((rng.next() % 12) as f64),
                6 => Value::record(vec![Value::Number(37.5), Value::Number(-122.)]),
                7 => Value::record(vec![Value::Number(0.), Value::Unit]),
                8 => Value::list(vec![Value::record(vec![Value::Unit])]),
                9 => Value::str("mv"),
                10 => Value::str("north"),
                _ => {
                    Value::str(&rng.text(&["sf", "sj", "λ", "\0", "\n", "ß", "İ", "a", "", "22nd"]))
                }
            };
            args.push(item);
        }
        let mut input = vec![];
        for item in &args {
            encode(item, &mut input);
        }
        let mut expected = vec![];
        match caltrain_data::Caltrain.query(src, &args) {
            Ok(v) => encode(&v, &mut expected),
            Err(error) => {
                let (tag, msg) = match error {
                    DataError::BadArguments(m) => (8, m),
                    DataError::Unavailable(m) => (9, m),
                    DataError::UnknownSource(m) => (10, m),
                    _ => unreachable!(),
                };
                expected.push(tag);
                encode(&Value::str(&msg), &mut expected);
            }
        }
        let n = k::ct_query(src.as_bytes(), &input, &mut reply).unwrap();
        assert_eq!(
            expected,
            &reply[..n as usize],
            "seed 177 case {i} {src} {input:?}"
        );
        count += 1;
    }
    count
}
