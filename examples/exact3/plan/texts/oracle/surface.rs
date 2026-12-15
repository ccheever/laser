use super::{vector, wire::*};
use exact_plan::{builder::PlanBuilder, surface_arguments::*, Value};
fn product(b: &[u8]) {
    let mut y = vec![];
    match declared(b) {
        Ok(m) => {
            y.push(1);
            for (s, args) in m {
                string(&mut y, &s);
                names(&mut y, args.iter())
            }
        }
        Err(e) => {
            y.push(0);
            y.extend(e.as_bytes())
        }
    }
    vector(20, b, &y);
}
fn compare(b: &PlanBuilder, bytes: &[u8]) {
    let known = declared(bytes).unwrap();
    let mut y = vec![];
    for issue in undeclared(b.plan(), &known) {
        string(&mut y, issue.surface());
        match issue {
            Undeclared::Name { argument, .. } => {
                y.push(1);
                string(&mut y, &argument)
            }
            Undeclared::Arity { passed, .. } => {
                y.push(0);
                word(&mut y, passed)
            }
        }
    }
    vector(21, &bindings(b.plan(), &known), &y)
}
fn emit<const N: usize>(s: &str, args: &[(&str, ())]) -> [u8; N] {
    let mut x = input(s);
    word(&mut x, args.len());
    for (name, _) in args {
        string(&mut x, name)
    }
    vector(18, &x, &(record_len(s, args) as u64).to_le_bytes());
    let data = record(s, args);
    vector(19, &x, &data);
    product(&data);
    data
}
fn borrow(issue: Undeclared) {
    let (tag, slots) = match &issue {
        Undeclared::Name { argument, surface } => (1, [argument.as_str(), surface.as_str()]),
        Undeclared::Arity { surface, .. } => (0, [surface.as_str(), ""]),
    };
    let index = slots
        .iter()
        .position(|s| std::ptr::eq(*s, issue.surface()))
        .unwrap();
    vector(22, &[tag], &[index as u8]);
}
pub fn harvest() {
    borrow(Undeclared::Name {
        surface: "dice".into(),
        argument: "extra".into(),
    });
    borrow(Undeclared::Name {
        surface: "é".into(),
        argument: "é".into(),
    });
    borrow(Undeclared::Arity {
        surface: "के".into(),
        passed: usize::MAX,
    });
    vector(23, &[], MARKER);
    emit::<{ record_len("", &[("", ())]) }>("", &[("", ())]);
    emit::<{ record_len("a\0b", &[("a", ()), ("b", ()), ("c", ()), ("d", ())]) }>(
        "a\0b",
        &[("a", ()), ("b", ()), ("c", ()), ("d", ())],
    );
    const F: &[(&str, ())] = &[("count", ()), ("session_carry", ())];
    const A: &[(&str, ())] = &[("count", ()), ("extra", ())];
    const U: &[(&str, ())] = &[("énergie", ()), ("नमस्ते", ()), ("_x1", ())];
    const NONE: &[(&str, ())] = &[];
    let record = emit::<{ record_len("dice", F) }>("dice", F);
    let empty = emit::<{ record_len("still", NONE) }>("still", NONE);
    let other = emit::<{ record_len("dice", &[("count", ())]) }>("dice", &F[..1]);
    let all = emit::<{ record_len("dice", A) }>("dice", A);
    emit::<{ record_len("wörld", U) }>("wörld", U);
    let padded = [b"\x7fELF padding".as_slice(), &record, b"tail\0\0"].concat();
    product(&padded);
    // A malformed duplicate fails at its bad field before conflict detection.
    product(&[record.as_slice(), MARKER, b"dice\0bad name\0\0"].concat());
    product(&[record.as_slice(), MARKER, b"dice\0"].concat());
    product(&[padded.as_slice(), &empty, &record].concat());
    product(b"no records here");
    product(&[record.as_slice(), &other].concat());
    product(&[record.as_slice(), &all].concat());
    product(&[empty.as_slice(), &record].concat());
    for i in 0..record.len() {
        product(&record[..i])
    }
    for field in [
        b"not an identifier".as_slice(),
        b"count\x07",
        b"\xff",
        b"\xc2\x80",
        b"a\x7f",
        b"a\x1f",
        b"\xc0\x80",
        b"\xc2\xa0",
        b"\xe2\x80\x83",
        b"\xe2\x80\x8b",
    ] {
        product(&[MARKER, b"dice\0", field, b"\0\0"].concat())
    }
    for raw in [
        b"\0\0".as_slice(),
        b"two words\0\0",
        b"\xff\0\0",
        b"x\0a\0b\0",
        b"x\0a\0a\0\0",
    ] {
        product(&[MARKER, raw].concat())
    }
    let mut seed = 7607u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = record;
        b[seed as usize % record.len()] = (seed >> 16) as u8;
        product(&b)
    }
    let mut b = PlanBuilder::new(0, 0);
    let one = b.constant(&Value::Number(1.));
    b.surface("dice", &[("count", one), ("extra", one)]);
    b.surface("dice", &[("extra", one)]);
    b.surface("chart", &[("series", one)]);
    compare(&b, &record);
    compare(&b, &all);
    b.surface("still", &[("extra", one)]);
    compare(&b, &[record.as_slice(), &empty].concat());
    b.surface("dice", &[("more", one), ("also", one)]);
    compare(&b, &record);
    let mut b = PlanBuilder::new(0, 0);
    let one = b.constant(&Value::Number(1.));
    let yes = b.constant(&Value::Bool(true));
    b.surface("dice", &[("", one)]);
    compare(&b, &record);
    compare(&b, &other);
    b.surface("dice", &[("", one), ("", yes)]);
    b.surface("dice", &[("", one), ("", yes)]);
    compare(&b, &other);
    b.surface("still", &[("", one)]);
    b.surface("chart", &[("", one), ("", yes), ("", one)]);
    compare(&b, &[empty.as_slice(), &record].concat());
    b.surface("dice", &[("", one), ("", yes), ("", one)]);
    compare(&b, &other);
}
