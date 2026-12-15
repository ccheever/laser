extern crate alloc;
#[path = "adapter/transport.rs"]
mod tx;
use exact_plan::{builder::PlanBuilder, mismatch, value, Plan, TypeKind, TypesId, Value as V};
use std::{fs::write, num::NonZeroU32};
fn part(d: &mut Vec<u8>, b: &[u8]) {
    d.extend(u32::try_from(b.len()).unwrap().to_le_bytes());
    d.extend(b);
}
fn case(d: &mut Vec<u8>, p: &Plan, ty: TypesId, v: &V, name: &str) {
    let mut body = vec![];
    part(&mut body, &tx::schema(p));
    part(&mut body, &tx::input(v));
    body.extend(ty.0.to_le_bytes());
    body.push(v.conforms(p, ty) as u8);
    body.push(v.typed(p, ty) as u8);
    part(&mut body, name.as_bytes());
    body.extend(
        p.field_index(ty, name)
            .map_or(u32::MAX, |x| u32::try_from(x).unwrap())
            .to_le_bytes(),
    );
    part(&mut body, mismatch(p, v, ty).as_bytes());
    part(d, &body);
}
fn display(d: &mut Vec<u8>, v: &V) {
    let mut body = vec![];
    part(&mut body, &tx::input(v));
    part(&mut body, &v.to_bytes());
    let mut s = String::new();
    value::untyped_json(v, &mut s);
    part(&mut body, s.as_bytes());
    part(&mut body, format!("{v:?}").as_bytes());
    part(&mut body, format!("{v:#?}").as_bytes());
    part(d, &body);
}
fn main() {
    let mut b = PlanBuilder::new(1, 1);
    let num = b.primitive(TypeKind::Number);
    let string = b.primitive(TypeKind::String);
    let station = b.record("Station", &[("id", string), ("name", string)]);
    let stations = b.list(station);
    let cap = b.list_with_maximum(num, NonZeroU32::new(2));
    let opt = b.option(cap);
    let boolean = b.primitive(TypeKind::Bool);
    let unit = b.primitive(TypeKind::Unit);
    let color = b.string_enum(&["red".into(), "蓝".into()]);
    let p = b.plan();
    assert_eq!(tx::extent(0), Some(0));
    assert_eq!(tx::extent(u32::MAX as usize), Some(u32::MAX));
    assert_eq!(tx::extent(u32::MAX as usize + 1), None);
    // The reference library is compiled with panic=abort. Observe each
    // bounds panic in a separate process before the abort can run.
    if let Some(op) = std::env::args().nth(1) {
        let invalid = TypesId(u32::MAX);
        std::panic::set_hook(Box::new(|info| {
            if info.to_string().contains("index out of bounds") {
                println!("bounds panic");
                std::process::exit(0);
            }
        }));
        match op.as_str() {
            "field" => {
                let _ = p.field_index(invalid, "x");
            }
            "typed" => {
                let _ = V::Unit.typed(p, invalid);
            }
            "conforms" => {
                let _ = V::Unit.conforms(p, invalid);
            }
            "mismatch" => {
                let _ = mismatch(p, &V::Unit, invalid);
            }
            _ => unreachable!(),
        }
        std::process::exit(1);
    }
    let mut d = vec![];
    let mut f = vec![];
    let mut values: Vec<V> = [
        0.,
        -0.,
        1.,
        -2.5,
        0.1,
        1e-5,
        123456.789,
        1e16,
        1e300,
        f64::NAN,
        f64::INFINITY,
    ]
    .into_iter()
    .map(V::Number)
    .collect();
    values.extend([
        V::Bool(true),
        V::str("a \"quoted\"\nline"),
        V::Unit,
        V::NONE,
        V::some(V::Number(0.5)),
    ]);
    let list = V::list(values.clone());
    values.push(V::record(vec![list.clone(), V::Number(-1e-7)]));
    values.push(list);
    values.extend([
        V::Number(f64::NEG_INFINITY),
        V::Number(f64::from_bits(1)),
        V::str(""),
        V::str("red"),
        V::str("蓝"),
        V::str("e\u{301}\0\t\u{7f}\\\u{1b}\r"),
        V::str(&"界".repeat(40)),
        V::str(&"界".repeat(41)),
        V::some(V::some(V::str("abc"))),
        V::list(vec![]),
        V::record(vec![]),
        V::str_shared_for_tests("bold"),
    ]);
    for v in &values {
        display(&mut f, v);
        case(&mut d, p, num, v, "");
    }
    for (ty, v, name) in [
        (station, V::record(vec![V::str("a")]), "name"),
        (
            station,
            V::record(vec![V::str("a"), V::str("A"), V::Unit]),
            "id",
        ),
        (station, V::record(vec![V::Bool(true)]), "x"),
        (
            stations,
            V::list(vec![
                V::record(vec![V::str("a"), V::str("A")]),
                V::record(vec![V::str("b"), V::str("B")]),
            ]),
            "",
        ),
        (
            stations,
            V::list(vec![V::record(vec![V::Number(1.), V::str("A")])]),
            "",
        ),
        (
            stations,
            V::list(vec![V::record(vec![V::str("mv"), V::str("Mountain View")])]),
            "",
        ),
        (station, V::list(vec![]), ""),
        (
            stations,
            V::list(vec![
                V::record(vec![V::str("a"), V::str("A")]),
                V::record(vec![V::str("b"), V::Unit]),
            ]),
            "",
        ),
        (num, V::some(V::Number(1.)), ""),
        (cap, V::list(vec![V::Number(0.); 3]), ""),
        (opt, V::some(V::list(vec![V::Number(0.); 2])), ""),
        (opt, V::some(V::list(vec![V::Number(0.); 3])), ""),
        (opt, V::some(V::list(vec![V::Number(f64::NAN)])), ""),
        (opt, V::NONE, ""),
        (boolean, V::Bool(false), ""),
        (unit, V::Unit, ""),
        (color, V::str("蓝"), "蓝"),
        (color, V::str("green"), "green"),
        (color, V::str("red"), "red"),
        (string, V::str("hello"), ""),
    ] {
        case(&mut d, p, ty, &v, name);
        display(&mut f, &v);
    }
    for byte in 0..=31u8 {
        display(&mut f, &V::str(&format!("a{}b", byte as char)));
    }
    let mut traits = vec![];
    for bits in [0u32, 1, 0x4000, 0x8000, 0xc000, 0xffff_ffff] {
        let p = exact_plan::page::Page::from_bits(bits);
        let mut body = bits.to_le_bytes().to_vec();
        part(&mut body, format!("{p:?}").as_bytes());
        part(&mut body, format!("{p:#?}").as_bytes());
        part(&mut traits, &body);
    }
    write("traits.bin", traits).unwrap();
    let mut items = vec![];
    for v in values {
        let a = exact_plan::Items::from([v.clone()]);
        let s = exact_plan::Str::from(v.text());
        let mut body = vec![];
        part(&mut body, &tx::input(&V::List(a.clone())));
        part(&mut body, format!("{a:?}").as_bytes());
        part(&mut body, format!("{a:#?}").as_bytes());
        part(&mut body, &tx::input(&V::str_shared_for_tests(&s)));
        part(&mut body, format!("{s:?}").as_bytes());
        part(&mut body, s.as_bytes());
        let mut quoted = String::new();
        value::quote_json(&s, &mut quoted);
        part(&mut body, quoted.as_bytes());
        part(&mut items, &body);
    }
    write("items.bin", items).unwrap();
    write("shape.bin", d).unwrap();
    write("display.bin", f).unwrap();
}
