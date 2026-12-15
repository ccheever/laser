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
    lengths();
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
#[path = "length_input.rs"]
mod input;
fn lengths() {
    use crate::{list_maximum as lm, Ref, Scope};
    use contract_syntax::parse;
    fn scalar(op: &str, p: &[u32], name: &str, value: Option<u32>) {
        record(
            op,
            p,
            name,
            "",
            "",
            "",
            value.is_none() as u32,
            &value.unwrap_or(0).to_le_bytes(),
        )
    }
    let ty = Ty::BoundedList(Box::new(Ty::Number), 4);
    for t in [
        ty.clone(),
        Ty::Unknown,
        Ty::Action(None),
        Ty::Action(Some(vec![Ty::Number, Ty::List(Box::new(ty.clone()))])),
        Ty::BoundedList(Box::new(ty.clone()), 0),
        Ty::BoundedList(Box::new(Ty::Bool), u32::MAX),
        Ty::Option(Box::new(ty.clone())),
    ] {
        let [tag, n] = input::pair(&t);
        scalar("maximum", &[0, tag, n], "", t.list_maximum());
        scalar(
            "maximum",
            &input::tree(&t),
            "",
            Some(t.contains_list_maximum() as u32),
        );
    }
    for raw in [
        "",
        "type S = { x: number }\n",
        "type S = { x: number[3] }\n",
        "type S = { x: option<string[2]> }\n",
    ] {
        let f = parse(raw).unwrap();
        scalar(
            "maximum",
            &input::file(&f),
            "",
            Some(lm::declared_in(&f) as u32),
        );
    }
    let span = Span::point(1, 3);
    let mut scope = Scope::default();
    scope.push(vec![("a".into(), Ref::Slot(0), ty.clone())]);
    let s = Shapes::default();
    let ident = |name: &str| Expr::Ident(name.into(), span);
    let a = || ident("a");
    let n = |v| Expr::Number(v, span);
    let call = |op: &str, args| Expr::Call(op.into(), args, span);
    let list = |len| Expr::List(vec![n(0.0); len], span);
    let length = || call("length", vec![a()]);
    let range = |x| call("range", vec![x]);
    let min = || call("min", vec![n(6.0), a(), n(3.0), n(5.0)]);
    let sample = |mode: u32, bound: u32, writer: bool, have: &Ty, x: &Expr| {
        let (mut p, names, nodes) = input::expression(mode, bound, writer, have, x, &s);
        for (j, node) in nodes.iter().enumerate() {
            if let Expr::Ident(..) = node {
                let t = crate::infer(node, &scope, &s).unwrap_or(Ty::Unknown);
                p[11 + 8 * j..13 + 8 * j].copy_from_slice(&input::pair(&t));
            }
        }
        let value = match mode {
            0 => Some(lm::fits(bound, x, have, &scope, &s, writer) as u32),
            1 => lm::range_maximum(x, &scope, &s),
            _ => {
                let Expr::List(xs, _) = x else { panic!() };
                lm::slice_maximum(xs)
            }
        };
        scalar("length", &p, &names, value)
    };
    for v in [
        -0.0,
        0.0,
        -1.,
        1.,
        0.5,
        1.5,
        2.0,
        2147483648.,
        4294967295.,
        4294967295.5,
        4294967296.,
        f64::INFINITY,
        f64::from_bits(0x7ff8000000000001),
    ] {
        sample(1, 0, false, &Ty::Unknown, &n(v))
    }
    for x in [
        min(),
        length(),
        call("min", vec![]),
        call("length", vec![]),
        call("abc", vec![n(1.)]),
        a(),
    ] {
        sample(1, 0, false, &Ty::Unknown, &x)
    }
    for xs in [
        vec![],
        vec![a(), n(2.)],
        vec![a(), n(2.), n(4.)],
        vec![a(), n(4.), n(2.)],
        vec![a(), n(2.), n(2.)],
        vec![a(), n(1.5), n(2.)],
        vec![a(), n(0.), a()],
    ] {
        sample(2, 0, false, &Ty::Unknown, &Expr::List(xs, span))
    }
    for (x, limit) in [
        (list(3), 3),
        (a(), 4),
        (ident("missing"), 1),
        (range(n(3.)), 3),
        (range(min()), 3),
        (range(length()), 4),
        (call("concat", vec![list(2), list(2)]), 4),
        (call("map", vec![a(), a()]), 4),
        (call("sortBy", vec![list(2), a()]), 2),
        (call("filter", vec![list(2), a()]), 2),
        (call("split", vec![]), 1),
        (call("other", vec![a()]), 1),
        (call("slice", vec![list(3), n(1.), n(8.)]), 2),
        (call("slice", vec![list(3), n(1.), n(2.)]), 1),
        (call("slice", vec![ident("no"), n(1.), n(6.)]), 5),
        (call("slice", vec![a(), a()]), 4),
        (
            call("flat", vec![Expr::List(vec![list(1), list(2)], span)]),
            3,
        ),
        (call("flat", vec![list(0)]), 1),
        (call("flat", vec![a()]), 4),
        (
            call("concat", vec![range(n(4294967295.)), list(1)]),
            u32::MAX,
        ),
        (call("concat", vec![a(), a()]), 8),
    ] {
        for maximum in [limit - 1, limit] {
            for writer in [false, true] {
                sample(0, maximum, writer, &Ty::Unknown, &x)
            }
        }
    }
    for x in [a(), call("flat", vec![a()]), n(3.)] {
        for v in [3, 4] {
            sample(0, v, false, &ty, &x)
        }
    }
}
