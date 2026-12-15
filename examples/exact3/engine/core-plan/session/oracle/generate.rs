// Feed the ABI canonical Value loans, including captures that are
// nonfinite and cannot come through the persisted plan decoder.
use exact_core_eval::{check_value, ValueError};
use exact_plan::{Plan, Value};
include!("params.rs");
include!("abi/session.rs");

struct Seed(u64);

impl Seed {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn number(&mut self) -> Value {
        let n = self.next();
        Value::Number(match n % 17 {
            0 => -0.,
            1 => f64::INFINITY,
            2 => f64::NEG_INFINITY,
            3 => f64::NAN,
            _ => f64::from_bits(n),
        })
    }

    fn text(&mut self) -> Value {
        let parts = ["", "a", "\0", "\n\r", "🗺", "💡", "e\u{301}", "\u{7f}", "é"];
        let mut s = String::new();
        for _ in 0..self.next()%9 {
            s.push_str(parts[self.next() as usize % parts.len()]);
        }
        Value::str(&s)
    }

    fn value(&mut self, depth: u8) -> Value {
        match self.next() % if depth == 0 { 5 } else { 8 } {
            0 => self.number(),
            1 => Value::Bool(self.next() & 1 == 1),
            2 => self.text(),
            3 => Value::Unit,
            4 => Value::NONE,
            5 => Value::some(self.value(depth-1)),
            tag => {
                let v = (0..self.next()%4).map(|_| self.value(depth-1)).collect();
                if tag == 6 { Value::list(v) } else { Value::record(v) }
            }
        }
    }

    fn argument(&mut self, kind: usize) -> Value {
        if self.next() % 3 == 0 { return self.value(6); }
        match kind {
            0 => self.number(),
            1 => Value::list((0..self.next()%7).map(|_| {
                let score = match self.next()%5 {
                    0 => Value::NONE,
                    1 => self.value(3),
                    _ => Value::some(self.number()),
                };
                Value::record(vec![Value::Bool(self.next() & 1 != 0), score, self.text()])
            }).collect()),
            2 => self.text(),
            _ => Value::Bool(self.next() & 1 != 0),
        }
    }
}

fn main() {
    let source = include_str!("parameters.rs").split_once("let source = r#\"").unwrap().1
        .split_once("\"#;").unwrap().0;
    let plan: Plan = contract::compile(source).unwrap();
    let schema = ParamSchema::new(&plan);
    let max = exact_plan::strings::MAX_STRING;
    let ty = plan.param(plan.actions[2].params.iter().next().unwrap()).ty;
    for (size, capture) in [(max-1, false), (max, false), (max+1, false), (max+1, true)] {
        let v = Value::str(&"x".repeat(size));
        let want = match check_value(&plan, ty, &v, capture) {
            Ok(()) => 0,
            Err(ValueError::StringTooLong) => 3,
            _ => panic!("unexpected string error at {size}"),
        };
        let name: &[u8] = if capture { b"@text" } else { b"text" };
        let status = ffi::cp_session_param(name, ty.0, &schema.rows, &schema.fields,
            &schema.names, &mut v.to_bytes(), &mut [0; 3]).unwrap();
        assert_eq!(status, want, "string length {size} capture {capture}");
    }
    let mut rng = Seed(0xa6c017aa7018);
    let mut counts = [0usize; 4];
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let kind = (rng.next() % 4) as usize;
        let ty = plan.param(plan.actions[kind].params.iter().next().unwrap()).ty;
        let capture = rng.next() & 1 != 0;
        let name: &[u8] = if capture { b"@field" } else { b"field" };
        let value = rng.argument(kind);
        let mut raw = value.to_bytes();
        let wanted = match check_value(&plan, ty, &value, capture) {
            Ok(()) => 0,
            Err(ValueError::Type) => 1,
            Err(ValueError::NonFinite) => 2,
            Err(ValueError::StringTooLong) => 3,
        };
        let check = |v: &mut [u8]| ffi::cp_session_param(
            name, ty.0, &schema.rows, &schema.fields, &schema.names, v, &mut [0; 96],
        ).unwrap();
        let got = check(&mut raw);
        assert_eq!(got, wanted, "case {i} kind {kind} capture {capture} bytes {:?}", value.to_bytes());
        counts[got as usize] += 1;
        if i % 16 == 0 {
            let mut bad = value.to_bytes();
            match (i / 16) % 4 {
                0 => bad.clear(),
                1 => { bad.pop(); },
                2 => bad.extend([((i / 64) & 255) as u8]),
                _ => bad = vec![2, 1, 0, 0, 0, 0x80 | (rng.next() as u8)],
            }
            assert!(Value::from_bytes(&bad).is_err());
            let mut copy = bad.clone();
            assert_eq!(check(&mut copy), 1, "invalid case {i} bytes {bad:?}");
            invalid += 1;
        }
    }
    println!("{} {} {} {} {}", counts.iter().sum::<usize>(), counts[0], counts[1], counts[2], invalid);
}
