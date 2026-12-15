// Display vectors for borrowed type rows. The expected spelling is always
// the pinned crate's Display, including std's escaping of enum strings.
use contract_syntax::{IdCarrier, Span, TypeExpr as T};
use std::io::Write;
use std::num::NonZeroU32;

include!("adapter/type_rows.rs");
fn emit_table() {
    let mut previous = false;
    println!("// Boundaries of scalars escaped as Unicode by the pinned Rust Debug.");
    print!("const CS_DEBUG_RANGES: Slice[u8]=b\"");
    for i in 0u32..=0x10ffff {
        let Some(c) = char::from_u32(i) else { continue };
        let escape = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if escape != previous {
            for b in i.to_le_bytes() {
                print!("\\x{b:02x}");
            }
            previous = escape;
        }
    }
    println!("\"");
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("ranges") {
        return emit_table();
    }
    let s = Span::point(1, 1);
    let mut v = vec![
        T::Infer(s),
        T::Named("Item".into(), s),
        T::Id("Entity".into(), IdCarrier::Number, s),
        T::Id("Å".into(), IdCarrier::String, s),
        T::Enum(vec![], s),
        T::Enum(
            vec![
                "".into(),
                "a\0\n\t\r\"'\\\x01".into(),
                "é🙂\u{301}\u{200d}\u{80}\u{10ffff}".into(),
            ],
            s,
        ),
        T::Action(None, s),
        T::Action(Some(vec![]), s),
    ];
    v.push(T::Action(Some(v.clone()), s));
    for n in [1, 9, 10, 1024, u32::MAX] {
        let t = T::BoundedList(
            Box::new(v.last().unwrap().clone()),
            NonZeroU32::new(n).unwrap(),
            s,
        );
        v.push(T::Option(Box::new(T::List(Box::new(t), s)), s));
    }
    let mut state = 0xdec0deu32;
    for _ in 0..96 {
        let mut words = vec![];
        for _ in 0..5 {
            let mut word = String::new();
            for _ in 0..10 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                if let Some(c) = char::from_u32(state % 0x110000) {
                    word.push(c);
                }
            }
            words.push(word);
        }
        v.push(T::Enum(words, s));
    }
    let mut out = std::fs::File::create("types.bin").unwrap();
    for t in &v {
        let mut d = Doc::default();
        let root = d.ty(t);
        let expected = t.to_string();
        for n in [
            root as usize,
            d.rows.len(),
            d.cells.len(),
            d.ranges.len(),
            d.edges.len(),
            d.bytes.len(),
            expected.len(),
        ] {
            out.write_all(&(n as u32).to_le_bytes()).unwrap();
        }
        for word in d
            .rows
            .into_iter()
            .chain(d.cells.into_iter().map(|w| w as u32))
            .chain(d.ranges)
            .chain(d.edges)
        {
            out.write_all(&word.to_le_bytes()).unwrap();
        }
        out.write_all(&d.bytes).unwrap();
        out.write_all(expected.as_bytes()).unwrap();
    }
    println!("{} type display vectors", v.len());
}
