// Feed the same primitive write boundary as the recorded session cases.
use exact_core_eval::{check_value, ValueError};
use exact_plan::{TypeKind, TypesId, Value};

#[allow(dead_code, unused_imports)]
mod native {
    include!("write_abi/write.rs");
}

struct Corpus(u64);

impl Corpus {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn value(&mut self, depth: usize) -> Value {
        match self.next() % if depth == 0 { 6 } else { 9 } {
            0 => Value::Number(f64::from_bits(self.next())),
            1 => Value::Number([0., -0., f64::INFINITY, f64::NEG_INFINITY, f64::NAN][self.index(5)]),
            2 => Value::Bool(self.next() & 1 == 0),
            3 => {
                let chunks = ["", "\0", "a", "\n", "\r\n", "e\u{301}", "\u{7f}", "界", "😀"];
                let mut s = String::new();
                for _ in 0..self.index(12) {
                    s.push_str(chunks[self.index(chunks.len())]);
                }
                Value::str(&s)
            }
            4 => Value::Unit,
            5 => Value::NONE,
            6 => Value::some(self.value(depth - 1)),
            op => {
                let items = (0..self.index(4)).map(|_| self.value(depth - 1)).collect();
                if op == 7 { Value::list(items) } else { Value::record(items) }
            }
        }
    }

    fn index(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
}

fn main() {
    let source = include_str!("event.contract").replace("  state third", "  state flag = false\n  state third");
    let plan = contract::compile(&source).unwrap();
    let types = [TypeKind::Number, TypeKind::Bool, TypeKind::String].map(|kind| {
        TypesId(u32::try_from(plan.types.iter().position(|t| t.kind == kind).unwrap()).unwrap())
    });
    let skip = std::env::args().nth(1).as_deref() == Some("--skip");
    let mut counts = [0u64; 4];
    let mut compare = |index: usize, value: Value, seed: u64| {
        let expected = match check_value(&plan, types[index], &value, false) {
            Ok(()) => 0,
            Err(ValueError::Type) => 1,
            Err(ValueError::NonFinite) => 2,
            Err(ValueError::StringTooLong) => 3,
        };
        let result = if skip { 0 } else { native::ffi::cp_session_cases_value(
            u32::try_from(index).unwrap(), &mut value.to_bytes(),
        ).unwrap() };
        if seed == 0 {
            assert_eq!(result, expected, "length mismatch at {} bytes", value.text_len());
        }
        assert_eq!(result, expected, "seed {seed:#x}, type {index}, value {value:?}");
        counts[usize::try_from(expected).unwrap()] += 1;
        expected
    };
    let max = exact_plan::strings::MAX_STRING;
    for n in [max - 1, max, max + 1] {
        let status = compare(2, Value::str(&"x".repeat(n)), 0);
        println!("length\t{n}\t{status}");
    }
    let mut rng = Corpus(0x3d42_92b0_52e7_a807);
    for _ in 0..1_000_000 {
        let seed = rng.0;
        compare(rng.index(types.len()), rng.value(6), seed);
    }
    println!("outcomes\t{}\t{}\t{}\t{}", counts[0], counts[1], counts[2], counts[3]);
}
