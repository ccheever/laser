extern crate alloc;
#[path = "adapter/transport.rs"]
mod tx;
use exact_plan::Value as V;
use std::fs::write;
fn part(d: &mut Vec<u8>, bytes: &[u8]) {
    d.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    d.extend(bytes);
}
fn main() {
    let mut buf = vec![];
    let mut values = vec![V::default(), V::NONE, V::Bool(false), V::Bool(true)];
    values.extend(
        [
            0,
            1,
            (-0.0f64).to_bits(),
            u64::MAX,
            0x7ff0000000000100,
            (-3.5f64).to_bits(),
        ]
        .map(|bits| V::Number(f64::from_bits(bits))),
    );
    for s in ["", "a", "\0", "é", "ééééééé", "éééééééx", "a shared string"] {
        values.push(V::str(s));
        values.push(V::str_shared_for_tests(s));
    }
    for n in [0, 1, 2, 14, 15, 32, 33, 64] {
        let src = (0..n).map(|i| V::Number(i as f64)).collect::<Vec<_>>();
        values.push(V::list(src.clone()));
        values.push(V::record(src));
    }
    values.push(V::some(V::NONE));
    values.push(V::some(V::str("é")));
    values.push(V::some(V::record(vec![V::Bool(false), V::Unit])));
    for v in values {
        let mut d = vec![];
        let (t, key) = match &v {
            V::Number(x) => (0, x.to_bits()),
            V::Bool(x) => (1, *x as u64),
            V::HeapStr(_) => (2, if v.text().is_empty() { 0 } else { 123 }),
            V::InlineStr(_) => (3, 0),
            V::Unit => (4, 0),
            V::Option(o) => (5, o.is_some() as u64),
            V::List(_) => (6, 100),
            V::Record(_) => (7, 200),
        };
        d.push(t);
        d.extend(key.to_le_bytes());
        part(&mut d, v.text().as_bytes());
        let x = if let Some(n) = v.as_number() {
            n.to_bits()
        } else if let Some(b) = v.as_bool() {
            b as u64
        } else {
            v.text_len() as u64
        };
        d.extend(x.to_le_bytes());
        d.extend(if t == 3 { v.str_identity().unwrap() } else { 0 }.to_le_bytes());
        d.push(V::same_str(&v, &v.clone()) as u8);
        d.push(V::same_str(&v, &V::str(v.text())) as u8);
        if let Some((input, len)) = match &v {
            V::Unit => Some((vec![], 0)),
            V::Option(Some(c)) => Some((tx::input(c), 1)),
            V::List(a) | V::Record(a) => Some((tx::items(a), a.len())),
            _ => None,
        } {
            d.extend(u32::try_from(len).unwrap().to_le_bytes());
            part(&mut d, &input);
            part(&mut d, &v.to_bytes());
        }
        part(&mut buf, &d);
    }
    write("variants.bin", buf).unwrap();
    let mut comparisons = vec![];
    let numbers = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::from_bits(1),
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(0xfff8000000000001),
        f64::from_bits(0x7ff0000000000001),
    ];
    for a in numbers {
        for b in numbers {
            let mut row = Vec::new();
            row.extend(a.to_bits().to_le_bytes());
            row.extend(b.to_bits().to_le_bytes());
            row.push(u8::from(V::Number(a) == V::Number(b)));
            part(&mut comparisons, &row);
        }
    }
    write("equality.bin", comparisons).unwrap();
}
