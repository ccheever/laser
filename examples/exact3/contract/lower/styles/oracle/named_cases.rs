use super::*;
use exact_forma as forma;
use exact_kernel_style::style::theme::typeface;
use exact_plan::StacksId;
use std::collections::BTreeMap;
include!("face_types.rs");
include!("face_body.rs");
include!("face_data.rs");
include!("type_rows.rs");
include!("named_body.rs");
include!("named_stream.rs");

pub fn run() {
    use forma::Kind::{Family, Length, Type};
    let mut cx = cx::LowerCx::new();
    for (name, kind, values) in [
        ("type", Type, vec!["12px"]),
        ("alt", Type, vec!["16px", "24px"]),
        ("mixed", Type, vec!["16px", "italic 24px"]),
        ("style", Type, vec!["italic 12px"]),
        ("weight", Type, vec!["400 12px"]),
        ("unknown", Type, vec!["not a size"]),
        ("missing", Type, vec!["italic 600 12px Aa"]),
        ("family", Family, vec!["Aa"]),
        ("choice", Family, vec!["Aa", "B"]),
        ("gap", Length, vec!["1em"]),
        ("empty", Type, vec![]),
    ] {
        cx.insert(
            name.to_string(),
            (kind, values.into_iter().map(String::from).collect()),
        );
    }
    let regular = DeclaredFont {
        stack: StacksId(0),
        faces: vec![(400, false)],
    };
    let declared = BTreeMap::from([("Aa".into(), regular)]);
    let names = [
        "type",
        " alt\u{85}",
        "mixed",
        "style",
        "weight",
        "unknown",
        "missing",
        "family",
        " choice ",
        "gap",
        "empty",
        "no",
        "",
    ];
    let at = |i| Span::point(i, 1);
    let leaf = |text: &str, i| {
        if text.is_empty() {
            Expr::None(at(i))
        } else {
            Expr::Str(text.into(), at(i))
        }
    };
    for first in names {
        for second in names {
            let value = Expr::Let {
                name: "v".to_string(),
                value: Box::new(leaf(first, 3)),
                body: Box::new(Expr::Ternary(
                    Box::new(Expr::Bool(false, at(10))),
                    Box::new(Expr::Ident("v".into(), at(11))),
                    Box::new(leaf(second, 4)),
                    at(12),
                )),
                span: at(2),
            };
            for (key, kind) in [("font", Type), ("font-family", Family)] {
                let a = Attr {
                    name: key.into(),
                    span: at(1),
                    written: true,
                    value: value.clone(),
                };
                let (leaves, _) = named_stream(&cx, &a);
                for children in [false, true] {
                    let result = tokens_named(&cx, &a, kind, &[], &declared, children);
                    let (code, expected) = match result {
                        Ok(None) => (0, vec![]),
                        Ok(Some(ids)) => (1, ids.iter().map(|x| *x as u8).collect()),
                        Err(e) => (
                            u64::from(e.span.line),
                            format!("{}\0{}", e.id, e.message).into_bytes(),
                        ),
                    };
                    let mut data = vec![kind as u8, u8::from(children)];
                    data.extend((leaves.len() as u32).to_le_bytes());
                    data.extend(&leaves);
                    data.extend(face_data(&[], &declared));
                    emit("named", key, &data, code, &expected);
                }
            }
        }
    }
}
