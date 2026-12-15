include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::form::{Builder, Fields, Form, Instruction::*, Type};
use exact_operation::{dry_run, CommitReceipt, Evaluation, Held, Reads, Value, Verdict};
use std::hint::black_box;
use std::time::Instant;
struct Snapshot;
impl<'a> Reads<'a> for Snapshot {
    type Row = u32;
    type Error = ();
    fn key(&self, c: u16, k: &[Value<'a>]) -> Result<Held<Option<u32>>, ()> {
        Ok(Held::Yes((c == 0 && k == [Value::Int(1)]).then_some(100)))
    }
    fn field(&self, r: u32, f: u32) -> Option<Value<'a>> {
        if r != 100 {
            return None;
        }
        match f {
            0 => Some(Value::Text("Old")),
            1 => Some(Value::Text("open")),
            _ => None,
        }
    }
}
fn sample(mut f: impl FnMut() -> [u8; 32], expected: [u8; 32]) -> u128 {
    let t = Instant::now();
    for _ in 0..10000 {
        assert_eq!(black_box(f()), expected);
    }
    t.elapsed().as_nanos()
}
fn main() {
    let mut builder = Builder::new(&[Type::Int, Type::Text], 3);
    for x in [
        Param(0),
        Key {
            collection: 0,
            arity: 1,
            slot: 0,
            absent: 0,
        },
        Field {
            slot: 0,
            field: 1,
            ty: Type::Text,
        },
        Text("open"),
        Compare(exact_operation::form::Compare::Eq),
        Require { code: 1 },
        Param(1),
        Set {
            collection: 0,
            slot: 0,
            fields: Fields::new(&[0]),
        },
    ] {
        builder.push(x).unwrap();
    }
    let mut data = builder.finish().unwrap();
    let size = data.len();
    data.extend(b"NewOldopen");
    let s = size as u64;
    let args = [2, 1, 1, s | (3 << 32)];
    let rows = [
        0,
        1,
        2,
        100,
        2,
        2,
        1,
        0,
        1,
        (s + 3) | (3 << 32),
        1,
        1,
        (s + 6) | (4 << 32),
    ];
    let mut ev = Evaluation::new();
    let mut words = [0; 452];
    let mut rust = || {
        let form = Form::decode(black_box(&data[..size])).unwrap();
        let d = dry_run(
            &form,
            black_box(&[Value::Int(1), Value::Text("New")]),
            black_box(&Snapshot),
            &mut ev,
        )
        .unwrap();
        assert_eq!(
            (d.verdict, d.changed_rows, d.changed_fields),
            (Verdict::Changed, 1, 1)
        );
        black_box(&ev);
        d.receipt.0
    };
    let mut k = || {
        let mut h = [0; 32];
        assert_eq!(
            ffi::op_execute(
                black_box(&data),
                size as u32,
                black_box(&args),
                black_box(&rows),
                &[1, 0, 0, 2, 8, 64, 0],
                &[],
                &mut words,
                &mut h
            )
            .unwrap(),
            0
        );
        assert_eq!((words[0], words[4], words[5]), (0, 1, 1));
        black_box(&words);
        h
    };
    let expected = rust();
    assert_eq!(expected, k());
    eprintln!("rename decode + dry run, 10000 calls/sample, receipt {:?}, Rust Evaluation {} bytes, K output {} bytes",CommitReceipt(expected),std::mem::size_of::<Evaluation<u32>>(),std::mem::size_of::<[u64;452]>());
    println!("sample,rust_ns,k_ns");
    for i in 0..5 {
        let (r, l) = if i % 2 == 0 {
            (sample(&mut rust, expected), sample(&mut k, expected))
        } else {
            let t = sample(&mut k, expected);
            (sample(&mut rust, expected), t)
        };
        println!("{i},{r},{l}");
    }
}
