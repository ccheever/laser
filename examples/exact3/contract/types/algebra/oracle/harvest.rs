use crate::{held, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span, TypeExpr};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
fn record(op: &str, p: &[u32], a: &str, b: &str, c: &str, d: &str, code: u32, output: &[u8]) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}
fn refusal(t: Result<(), TypeError>, id: &str) -> (u32, String) {
    match t {
        Ok(()) => (0, String::new()),
        Err(e) => {
            assert_eq!(id, e.id);
            (1, e.message)
        }
    }
}
fn holds() {
    let span = Span::point(3, 1);
    let values = [
        (Ty::Action(None), 11),
        (Ty::Action(Some(vec![])), 11),
        (Ty::String, 4),
        (Ty::Unknown, 12),
    ];
    for (t, tag) in &values {
        for (v, u) in &values {
            let (status, message) = refusal(held::compared(t, v, span), "type-operand");
            record(
                "hold",
                &[2, *tag, *u],
                &t.to_string(),
                &v.to_string(),
                "",
                "",
                status,
                message.as_bytes(),
            );
        }
        for holder in ["a list", "`some(…)`", "a derive of the root"] {
            for ident in [false, true] {
                let name = if ident { "launch" } else { "" };
                let x = if ident {
                    Expr::Ident(name.into(), span)
                } else {
                    Expr::Str("".into(), span)
                };
                let (status, message) = refusal(held::value(t, &x, holder), "type-action-held");
                record(
                    "hold",
                    &[1, *tag, ident as u32],
                    name,
                    holder,
                    "",
                    "",
                    status,
                    message.as_bytes(),
                );
            }
        }
    }
    for shadow in [false, true] {
        let mut s = Shapes::default();
        if shadow {
            s.map.insert("action".into(), vec![]);
        }
        for (t, form, name) in [
            (TypeExpr::Named("action".into(), span), 0, "action"),
            (TypeExpr::Action(None, span), 1, "action"),
            (TypeExpr::Action(Some(vec![]), span), 2, "action"),
            (TypeExpr::Named("string".into(), span), 0, "string"),
        ] {
            let t = TypeExpr::Option(Box::new(t), Span::point(9, 7));
            let got = s.resolve_value(&t, "shape");
            if let Err(e) = &got {
                assert_eq!(e.span, span);
            }
            let (status, message) = refusal(got.map(drop), "type-action-held");
            record(
                "hold",
                &[3, form, shadow as u32],
                name,
                "shape",
                "",
                "",
                status,
                message.as_bytes(),
            );
        }
    }
}
pub fn run() {
    holds();
    depths();
}
fn depths() {
    let span = Span::point(2, 3);
    let mut s = Shapes::default();
    for name in [
        "number", "string", "bool", "unit", "action", "Row", "Node", "Boolean", "",
    ] {
        for bits in 0..4 {
            s.map.clear();
            s.tagged_enums.clear();
            if bits & 1 != 0 {
                s.map.insert(name.into(), vec![]);
            }
            if bits & 2 != 0 {
                s.tagged_enums.insert(name.into(), vec![]);
            }
            let ty = TypeExpr::List(
                Box::new(TypeExpr::Option(
                    Box::new(TypeExpr::Named(name.into(), span)),
                    span,
                )),
                span,
            );
            let result = s.resolve_unbounded(&ty);
            let mut out = vec![];
            let code = match result {
                Ok(t) => {
                    let mut leaf = &t;
                    while let Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) = leaf {
                        out.push(tag(leaf) as u8);
                        leaf = x;
                    }
                    out.reverse();
                    tag(leaf)
                }
                Err(_) => 15,
            };
            record(
                "resolve",
                &[13, bits & 1, bits >> 1, 8, 7],
                name,
                "",
                "",
                "",
                code,
                &out,
            );
        }
    }
    for (ty, kind) in [
        (TypeExpr::Action(Some(vec![]), span), 14),
        (TypeExpr::Action(None, span), 11),
        (TypeExpr::Infer(span), 12),
        (TypeExpr::Enum(vec![], span), 0),
        (
            TypeExpr::Id("n".into(), contract_syntax::IdCarrier::Number, span),
            1,
        ),
    ] {
        let s = Shapes::default();
        let (code, msg) = match s.resolve_unbounded(&ty) {
            Ok(t) => (
                if matches!(t, Ty::Action(Some(_))) {
                    14
                } else {
                    tag(&t)
                },
                String::new(),
            ),
            Err(e) => {
                assert_eq!(e.id, "type-inferred-shape");
                (16, e.message)
            }
        };
        record(
            "resolve",
            &[kind, 0, 0],
            "",
            "",
            "",
            "",
            code,
            msg.as_bytes(),
        );
    }
    for (leaf, known) in [
        (Ty::Record("A".into()), None),
        (Ty::TaggedEnum("A".into()), Some(60)),
        (Ty::Number, None),
        (Ty::Record("A".into()), Some(1)),
    ] {
        let mut s = Shapes::default();
        if let Some(d) = known {
            s.depths.insert("A".into(), d);
        }
        for count in [0, 1, 4, 5, 62, 63, 64, 65] {
            for nested in [false, true] {
                let mut t = leaf.clone();
                let mut p = vec![0, tag(&t), known.is_some() as u32, known.unwrap_or(0)];
                if nested {
                    t = Ty::Option(Box::new(Ty::Option(Box::new(t))));
                }
                for _ in 0..count {
                    t = Ty::List(Box::new(t));
                    p.push(8);
                }
                if nested {
                    p.extend([7, 7]);
                }
                record("depth", &p, "", "", "", "", s.depth(&t), &[]);
                let (status, msg) = match s.bounded(&t, span) {
                    Ok(()) => (0, String::new()),
                    Err(e) => (
                        match e.id {
                            "type-option-option" => 1,
                            "type-too-deep" => 2,
                            _ => panic!(),
                        },
                        e.message,
                    ),
                };
                p[0] = 2;
                record(
                    "depth",
                    &p,
                    &t.to_string(),
                    &leaf.to_string(),
                    "",
                    "",
                    status,
                    msg.as_bytes(),
                );
            }
        }
    }
    for n in 0..=15 {
        let mut s = Shapes::default();
        let mut p = vec![0; n + 2];
        p[0] = n as u32;
        p[1] = p.len() as u32;
        for i in 0..n {
            let mut fields = vec![];
            for child in [i + 1, i + 3] {
                if child >= n {
                    continue;
                }
                p.extend([1, child as u32]);
                fields.push((
                    format!("f{child}"),
                    Ty::List(Box::new(Ty::Record(child.to_string()))),
                ));
            }
            if i % 3 == 0 {
                fields.push(("z".into(), Ty::Option(Box::new(Ty::Bool))));
                p.extend([1, u32::MAX]);
            }
            s.map.insert(i.to_string(), fields);
            p[i + 2] = p.len() as u32;
        }
        s.measure_shapes();
        let depths = (0..n)
            .flat_map(|i| s.depths[&i.to_string()].to_le_bytes())
            .collect::<Vec<_>>();
        record("measure", &p, "", "", "", "", 0, &depths);
    }
}
pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
