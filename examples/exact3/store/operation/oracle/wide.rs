// Sizes deliberately outside the small Pilot frame format. Compare all
// receipt bytes natively with Rust, then with the integrated surface.
include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::form::{Builder, Fields, Form, Instruction::*, Type};
use exact_operation::{dry_run, Evaluation, Held, Reads, Value, Verdict};
struct Store<'a>(&'a str);
impl<'a> Reads<'a> for Store<'a> {
    type Row = u32;
    type Error = ();
    fn key(&self, c: u16, k: &[Value<'a>]) -> Result<Held<Option<u32>>, ()> {
        Ok(Held::Yes(
            (c == 1 && k == [Value::Text(self.0)]).then_some(11),
        ))
    }
    fn field(&self, r: u32, f: u32) -> Option<Value<'a>> {
        (r == 11 && f == 7).then_some(Value::Text(self.0))
    }
}
fn pack(data: &mut Vec<u8>, s: &str) -> u64 {
    let offset = u32::try_from(data.len()).unwrap();
    data.extend(s.as_bytes());
    u32::try_from(data.len()).unwrap();
    u64::from(offset) | ((s.len() as u64) << 32)
}
fn check(bytes: Vec<u8>, args: &[Value], store: &Store, expected: Verdict) {
    let form = Form::decode(&bytes).unwrap();
    let mut ev = Evaluation::new();
    let dry = dry_run(&form, args, store, &mut ev).unwrap();
    assert_eq!(dry.verdict, expected);
    let mut data = bytes.clone();
    let mut packed = Vec::new();
    for &v in args {
        let Value::Text(s) = v else { unreachable!() };
        packed.extend([1, pack(&mut data, s)]);
    }
    let key = pack(&mut data, store.0);
    let rows = [1, 1, 2, 11, 1, 1, key, 7, 1, key];
    let mut words = [0; 452];
    let mut receipt = [0; 32];
    assert_eq!(
        ffi::op_execute(
            &data,
            bytes.len() as u32,
            &packed,
            &rows,
            &[1, 0, 0, 2, 8, 64, 0],
            &[],
            &mut words,
            &mut receipt
        )
        .unwrap(),
        0
    );
    let verdict = match expected {
        Verdict::Changed => 0,
        Verdict::Unchanged => 1,
        Verdict::Arguments => 4,
        _ => unreachable!(),
    };
    assert_eq!(
        (words[0], words[4], words[5]),
        (verdict, dry.changed_rows as u64, dry.changed_fields as u64)
    );
    assert_eq!(receipt, dry.receipt.0);
    println!(
        "{} bytes {} arguments {:?}",
        bytes.len(),
        args.len(),
        receipt
    );
}
fn main() {
    boundaries();
    for n in [0, 1 << 20, 64 << 20] {
        let s = "x".repeat(n);
        let mut b = Builder::new(&[Type::Text], 1);
        for op in [
            Param(0),
            Bytes,
            Int(n as i64),
            Compare(exact_operation::form::Compare::Eq),
            Require { code: 0 },
        ] {
            b.push(op).unwrap();
        }
        check(
            b.finish().unwrap(),
            &[Value::Text(&s)],
            &Store(""),
            Verdict::Unchanged,
        );
    }
    let key = "a".repeat(1 << 20);
    let mut changed = key.clone();
    changed.pop();
    changed.push('b');
    for (s, expected) in [(&key, Verdict::Unchanged), (&changed, Verdict::Changed)] {
        let mut b = Builder::new(&[Type::Text, Type::Text], 1);
        for op in [
            Param(0),
            Key {
                collection: 1,
                arity: 1,
                slot: 0,
                absent: 0,
            },
            Param(1),
            Set {
                collection: 1,
                slot: 0,
                fields: Fields::new(&[7]),
            },
        ] {
            b.push(op).unwrap();
        }
        check(
            b.finish().unwrap(),
            &[Value::Text(&key), Value::Text(s)],
            &Store(&key),
            expected,
        );
    }
    check(
        Builder::new(&[], 0).finish().unwrap(),
        &[Value::Text("x"); 300],
        &Store(""),
        Verdict::Arguments,
    );
}

// Inputs that cannot be passed through the typed reference. Pin both
// boundary refusals and the lack of observable changes on rejected data.
fn boundaries() {
    let mut data = Builder::new(&[], 0).finish().unwrap();
    data.push(255);
    let size = data.len() as u32 - 1;
    let call = |n, a: &[u64], r: &[u64], p: &[u64], x: &[u8], w: usize, h: usize| {
        let mut ev = [0; 452];
        let status =
            ffi::op_execute(&data, n, a, r, p, x, &mut ev[..w], &mut [0; 32][..h]).unwrap();
        assert_eq!(ev[3..6], [0; 3]);
        status
    };
    let policy = &[0; 7];
    for args in [
        &[1u64, (1 << 32) | size as u64][..],
        &[1, 21],
        &[1, u32::MAX as u64],
        &[1, (u32::MAX as u64) << 32],
        &[9, 0],
        &[2],
        &[3, 2],
    ] {
        assert_eq!(call(size, args, &[], policy, &[], 452, 32), 20);
    }
    assert_eq!(call(size, &[], &[], policy, &[], 451, 32), 19);
    assert_eq!(call(size, &[], &[], policy, &[], 452, 31), 19);
    assert_eq!(call(size + 2, &[], &[], policy, &[], 452, 32), 3);
    assert_eq!(call(size, &[], &[], &policy[..6], &[], 452, 32), 20);
    for rows in [
        &[0u64, 1][..],
        &[1, 1, 2, 5, 0, 1, (1 << 32) | size as u64],
        &[0, 5, 0, 0, 0],
    ] {
        assert_eq!(call(size, &[], rows, policy, &[], 452, 32), 20);
    }
    assert_eq!(
        call(size, &[], &[], &[5, 0, 0, 0, 0, 0, 0], &[], 452, 32),
        20
    );
    assert_eq!(call(size, &[], &[], policy, &[0; 31], 452, 32), 20);
    eprintln!("16 boundary cases passed");
}
