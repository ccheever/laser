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
    identities();
    tagged();
    finite();
    list_cases();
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
#[path = "ty_input.rs"]
mod tape;
fn identities() {
    use crate::{ids, Ref, Scope};
    use contract_syntax::IdCarrier::{Number as Num, String as Str};
    use tape::{id, Tape};
    let key = Ty::Id("Note".into(), Num);
    let text = Ty::Id("Note".into(), Str);
    let other = Ty::Id("Tag".into(), Str);
    let colors = Ty::Enum(vec!["red".into(), "red".into(), "blue".into()]);
    let escapes = Ty::Enum(vec![
        "\0\r\n'\\\"\t\u{7f}\u{1f}\u{301}\u{feff}\u{10ffff}❤️".into(),
        "".into(),
    ]);
    let list = |t| Ty::List(Box::new(t));
    let short = |n| Ty::BoundedList(Box::new(Ty::Number), n);
    let opt = |t| Ty::Option(Box::new(t));
    let act = |t| Ty::Action(Some(vec![opt(t), Ty::String]));
    let record_ty = |s: &str| Ty::Record(s.into());
    let types = [
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Unknown,
        key.clone(),
        text.clone(),
        other.clone(),
        colors.clone(),
        escapes,
        Ty::Enum(vec!["blue".into(), "green".into(), "green".into()]),
        Ty::Enum(vec![]),
        Ty::TaggedEnum("A".into()),
        Ty::TaggedEnum("B".into()),
        record_ty("A"),
        record_ty("B"),
        record_ty("Entry"),
        list(Ty::String),
        list(Ty::Unknown),
        list(Ty::Number),
        list(record_ty("Entry")),
        list(record_ty("Router")),
        short(0),
        short(3),
        short(4),
        short(u32::MAX),
        opt(Ty::Number),
        opt(Ty::String),
        opt(key.clone()),
        opt(text.clone()),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        act(key.clone()),
        act(text.clone()),
        act(Ty::Unknown),
        act(colors.clone()),
        Ty::Action(Some(vec![Ty::Number])),
    ];
    for (i, t) in types.iter().enumerate() {
        let mut x = Tape::default();
        x.put(t);
        record(
            "display",
            &x.words,
            &x.pool,
            "",
            "",
            "",
            0,
            t.to_string().as_bytes(),
        );
        let mut p = vec![2];
        p.extend(&x.words);
        record(
            "roster",
            &p,
            "",
            &x.pool,
            "",
            "",
            ids::contains(t) as u32,
            &[],
        );
        for s in [
            "number",
            "number | string",
            "string",
            "any",
            "bool",
            "list<number>",
            "list<string>",
            "list<Entry>",
            "option<number>",
            "option<string>",
            "Entry",
            "A",
            "?",
        ] {
            if t.matches_roster(s)
                || i % 6 == 0
                || matches!(s, "list<number>" | "any")
                || i == 21
                || i == 27
            {
                p[0] = 1;
                record(
                    "roster",
                    &p,
                    s,
                    &x.pool,
                    "",
                    "",
                    t.matches_roster(s) as u32,
                    &[],
                );
            }
        }
    }
    for s in [
        "Router",
        "Entry",
        "Geometry",
        "SharedFiles",
        "unknown",
        "any",
        "bool",
        "number",
        "string",
        "option<number>",
        "option<string>",
        "list<Entry>",
        "list<number>",
        "list<string>",
    ] {
        let t = ids::from_roster_ty(s);
        let inner = match &t {
            Ty::List(a) | Ty::Option(a) => tag(a),
            _ => 0,
        };
        record("roster", &[0], s, "", "", "", tag(&t) + (inner << 8), &[]);
    }
    let mut seed = 0x8ff1ee75u32;
    for (i, a) in types.iter().enumerate() {
        for (j, b) in types.iter().enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = a.unify(b);
            if r.is_none()
                && seed % 19 != 0
                && !(i >= 30 && j >= 30)
                && !(i >= 5 && i <= 7 && j <= 7)
                && !(i >= 12 && i <= 15 && j >= 12 && j <= 15)
            {
                continue;
            }
            let mut x = Tape::default();
            x.put(a);
            let split = x.words.len();
            x.put(b);
            let mut p = vec![split as u32];
            p.extend(&x.words);
            let mut result = Tape::default();
            if let Some(t) = r {
                result.put(&t)
            }
            let bytes = result
                .words
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect::<Vec<_>>();
            record("unify", &p, &x.pool, &result.pool, "", "", 0, &bytes);
        }
    }
    let span = Span::point(1, 3);
    let left = Span::at(2, 3, 5, 7);
    let right = Span::at(2, 3, 5, 8);
    for a in [&key, &text, &other, &Ty::Number, &Ty::String, &colors] {
        let (x, c) = id(a);
        for b in [&key, &text, &other, &Ty::Number, &Ty::Bool] {
            let (y, d) = id(b);
            let s = Shapes::default();
            let (status, msg) = match ids::check_eq(a, b, left, right, span, &s) {
                Ok(()) => (
                    s.prints_id_to_string(left) as u32 + 2 * s.prints_id_to_string(right) as u32,
                    String::new(),
                ),
                Err(e) => (
                    match e.id {
                        "type-id-raw" => 4,
                        "type-id-mismatch" => 3,
                        _ => panic!(),
                    },
                    e.message,
                ),
            };
            let ta = a.to_string();
            let tb = b.to_string();
            record(
                "id",
                &[0, tag(a), tag(b), c, d],
                &ta,
                &tb,
                x,
                y,
                status,
                msg.as_bytes(),
            );
            record(
                "id",
                &[1, tag(a), tag(b), c, d],
                &ta,
                &tb,
                x,
                y,
                0,
                ids::mismatch_hint(a, b).as_bytes(),
            );
            let e = ids::refuse_op("addition", a, b, span);
            record(
                "id",
                &[2, tag(a), tag(b), c, d],
                &ta,
                &tb,
                "addition",
                y,
                if e.is_some() { 5 } else { 0 },
                e.map(|x| x.message).unwrap_or_default().as_bytes(),
            );
        }
    }
    let s = Shapes::default();
    for t in [
        &key,
        &Ty::Unknown,
        &Ty::String,
        &Ty::Number,
        &colors,
        &Ty::Bool,
    ] {
        let mut scope = Scope::default();
        scope.push(vec![("v".into(), Ref::Param(0), t.clone())]);
        let expr = Expr::Ident("v".into(), span);
        let have = crate::infer(&expr, &scope, &s).unwrap();
        for carrier in [Num, Str] {
            let r = ids::infer_parse_id("Key", carrier, &expr, &scope, &s);
            let (status, msg) = refusal(r.map(drop), "type-id-parse");
            record(
                "id",
                &[3, tag(&have), 0, (carrier == Num) as u32, 0],
                &have.to_string(),
                "",
                "Key",
                "",
                8 * status,
                msg.as_bytes(),
            );
        }
        let r = ids::infer_format_id(&[expr], span, &scope, &s);
        let (status, msg) = refusal(r.map(drop), "type-argument");
        record(
            "id",
            &[5, tag(&have), 0, 0, 0],
            &have.to_string(),
            "",
            "",
            "",
            7 * status,
            msg.as_bytes(),
        );
    }
    for count in [0, 1, 2, 10] {
        let mut scope = Scope::default();
        scope.push(vec![("v".into(), Ref::Param(0), key.clone())]);
        let r = ids::infer_format_id(
            &vec![Expr::Ident("v".into(), span); count],
            span,
            &scope,
            &s,
        );
        let (status, msg) = refusal(r.map(drop), "type-arity");
        record(
            "id",
            &[4, count as u32, 0, 0, 0],
            "",
            "",
            "",
            "",
            6 * status,
            msg.as_bytes(),
        )
    }
    let mut marks = vec![];
    for loc in [
        left,
        left,
        right,
        span,
        Span::at(1, 3, 5, 7),
        Span::at(2, 1, 5, 7),
        Span::at(2, 3, 6, 7),
        left,
    ] {
        let mut p = vec![loc.line, loc.col, loc.end_col, loc.source_id];
        p.extend(&marks);
        let before = s.prints_id_to_string(loc);
        s.mark_id_print(loc);
        assert!(s.prints_id_to_string(loc));
        if !before {
            marks.extend_from_slice(&p[..4]);
        }
        record(
            "mark",
            &p,
            "",
            "",
            "",
            "",
            before as u32,
            &marks
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>(),
        );
    }
}
#[path = "tag_input.rs"]
mod tagged_input;
fn tagged() {
    use crate::{check_declarations, tagged_enums as te, Scope};
    use contract_syntax::parse;
    let point = Span::point(1, 1);
    let file =
        parse("enum Node = Done | More(n: number, label: string) | End(last: bool)\n").unwrap();
    for bits in 0..4 {
        let mut s = Shapes::default();
        if bits & 1 != 0 {
            s.map.insert("Node".into(), vec![]);
        }
        if bits & 2 != 0 {
            s.tagged_enums.insert("Node".into(), vec![]);
        }
        let (code, msg) = refusal(te::register_names(&file, &mut s), "type-duplicate-enum");
        record(
            "variant",
            &[0, bits & 1, bits >> 1, 0, 0],
            "Node",
            "",
            "",
            "",
            code,
            msg.as_bytes(),
        );
    }
    let mut graphs = vec![
        "".to_owned(),
        "enum E = End | Next(e: E)\n".into(),
        "enum E = End | Next(e: F)\nenum F = Last | Next(z: G)\nenum G = Back(a: F)\n".into(),
        "enum E = End | Next(e: F, a: F)\nenum F = One | Two\n".into(),
    ];
    for name in ["string", "action", "Row"] {
        graphs.push(format!(
            "enum Node = Done | More(value: option<{name}>[])\ntype {name} = {{ back: Node }}\n"
        ));
    }
    for raw in graphs {
        let f = parse(&raw).unwrap();
        let mut s = Shapes::default();
        for shape in &f.shapes {
            s.map.insert(shape.name.clone(), vec![]);
        }
        te::register_names(&f, &mut s).unwrap();
        let (p, pool, spans) = tagged_input::graph(&f, &s);
        let (code, msg) = match check_declarations(&f, None) {
            Ok(_) => (0, String::new()),
            Err(e) => {
                assert_eq!(e.id, "type-enum-recursive");
                (
                    (spans.iter().position(|s| *s == e.span).unwrap() + 1) as u32,
                    e.message,
                )
            }
        };
        record("cycles", &p, &pool, "", "", "", code, msg.as_bytes());
    }
    let s = check_declarations(&file, None).unwrap();
    let sizes = file.enums[0]
        .variants
        .iter()
        .map(|v| v.fields.len() as u32)
        .collect::<Vec<_>>();
    let mut output = vec![];
    for (i, (_, fs)) in s.tagged_enums["Node"].iter().enumerate() {
        for k in std::iter::once(u32::MAX).chain(0..fs.len() as u32) {
            output.extend((i as u32).to_le_bytes());
            output.extend(k.to_le_bytes());
        }
    }
    record("plan", &sizes, "", "", "", "", 0, &output);
    for name in ["Node", "Missing"] {
        for v in ["Done", "More", "End", "Nope"] {
            let (p, pool, _) = tagged_input::rows(&s, name, 2, 0);
            record(
                "variant",
                &p,
                name,
                v,
                &pool,
                "",
                s.enum_variant_offset(name, v).unwrap_or(0) as u32,
                &[],
            );
            let num = Expr::Number(3., point);
            let txt = Expr::Str("x".into(), Span::point(1, 2));
            for args in [
                vec![],
                vec![num.clone()],
                vec![num.clone(), txt.clone()],
                vec![txt.clone(), num.clone()],
                vec![num.clone(), num.clone()],
                vec![num.clone(), txt.clone(), txt.clone()],
            ] {
                let scope = Scope::default();
                let (mut p, pool, fields) = tagged_input::rows(&s, name, 5, args.len());
                let mut detail = String::new();
                let (code, msg) = match te::infer_variant(name, v, &args, point, &scope, &s) {
                    Ok(ty) => {
                        assert_eq!(ty, Ty::TaggedEnum(name.into()));
                        p[3] = args.len() as u32;
                        (0, String::new())
                    }
                    Err(e) => {
                        let code = match e.id {
                            "type-unknown-enum" => 2,
                            "type-unknown-variant" => 3,
                            "type-arity" => 4,
                            "type-argument" => {
                                let j = if v == "More" && matches!(&args[0], Expr::Number(..)) {
                                    1
                                } else {
                                    0
                                };
                                p[0] = 6;
                                p[3] = j as u32;
                                let want = fields[s.enum_variant_offset(name, v).unwrap() - 1 + j];
                                let have = crate::infer(&args[j], &scope, &s).unwrap();
                                detail = have.to_string();
                                p[4] = detail.len() as u32;
                                detail.push_str(&crate::ids::mismatch_hint(want, &have));
                                5
                            }
                            _ => panic!("{e:?}"),
                        };
                        (code, e.message)
                    }
                };
                if p[3] != 0 || code == 5 {
                    let mut q = p.clone();
                    q[0] = 5;
                    q[4] = 0;
                    let offset = s.enum_variant_offset(name, v).unwrap() as u32;
                    for j in 0..(p[3] + (code == 5) as u32) {
                        q[3] = j;
                        record("variant", &q, name, v, &pool, "", offset + 31 + j, &[]);
                    }
                }
                record("variant", &p, name, v, &pool, &detail, code, msg.as_bytes());
            }
        }
        let (mut p, pool, _) = tagged_input::rows(&s, name, 4, 0);
        if let Some(fields) = s.enum_record_fields(name) {
            let Ty::Enum(tags) = &fields[0].1 else {
                panic!()
            };
            for tag in tags {
                record("variant", &p, name, "", &pool, "", 0, tag.as_bytes());
                p[3] += 1
            }
            record("variant", &p, name, "", &pool, "", 1, &[]);
            p[0] = 3;
            p[3] = 0;
            for (k, (label, _)) in fields.iter().enumerate() {
                record(
                    "variant",
                    &p,
                    name,
                    "",
                    &pool,
                    "",
                    if k == 0 { 0 } else { 31 + k as u32 },
                    label.as_bytes(),
                );
                p[3] += 1;
            }
            record("variant", &p, name, "", &pool, "", 1, &[]);
        } else {
            record("variant", &p, name, "", &pool, "", 2, &[])
        }
    }
}
#[path = "enum_input.rs"]
mod finite_input;
fn finite() {
    use crate::{enums as e, Scope};
    use std::sync::{atomic::Ordering, Arc};
    let scope = Scope::default();
    let point = Span::point(3, 2);
    let shapes = Shapes::default();
    let literal = |name: &str| Expr::Str(name.into(), point);
    let list = |v| Expr::List(v, point);
    let number = Expr::Number(42., point);
    let set = |xs: &[&str]| Ty::Enum(xs.iter().map(|s| s.to_string()).collect());
    let color = set(&["red", "blue"]);
    for (w, raw) in [
        (&[][..], ""),
        (&["red", "blue"], "re"),
        (&["red", "blue"], "red"),
        (&["red", "blue"], "reed"),
        (&["red", "blue"], "red!"),
        (&["red", "blue"], "rde"),
        (&["red", "blue"], "red\n"),
        (&["red", "blue"], "RED"),
        (&["red", "blue"], "Blue"),
        (&["red", "blue"], "GREEN"),
        (&["red", "red"], "RED"),
        (&["red", "Red"], "RED"),
        (&["red", "bed"], "led"),
        (&["π", "α"], "β"),
        (&["", "xx"], ""),
        (&["x"], ""),
        (&["ok"], "\n\\\"'\0"),
    ] {
        let t = set(w);
        let x = literal(raw);
        let Ty::Enum(values) = &t else { unreachable!() };
        for mode in 0..4 {
            let (p, pool) = finite_input::members(values, mode);
            let mut s = Shapes::default();
            if mode == 2 {
                s.expanded_comparison = Some(Arc::default());
            }
            let (code, msg) = match mode {
                0 => (
                    (!e::accepts_expr(&t, &x, &Ty::String, &scope, &s)) as u32,
                    String::new(),
                ),
                3 => {
                    let hint = e::rejection(&t, &x);
                    ((!hint.is_empty()) as u32, hint)
                }
                _ => {
                    let (status, msg) =
                        refusal(e::compare_literal(&t, &x, &s), "type-enum-comparison");
                    let deferred = s
                        .expanded_comparison
                        .is_some_and(|f| f.load(Ordering::Relaxed));
                    (status + 2 * deferred as u32, msg)
                }
            };
            record(
                "member",
                &p,
                raw,
                &pool,
                &t.to_string(),
                "",
                code,
                msg.as_bytes(),
            );
        }
    }
    let open = Ty::List(Box::new(Ty::String));
    let bounded = |n| Ty::BoundedList(Box::new(color.clone()), n);
    let t = bounded(2);
    let present = Ty::Option(Box::new(color.clone()));
    let too_many = list(vec![literal("red"), literal("red"), literal("rex")]);
    for (w, h, x) in [
        (&t, &open, too_many.clone()),
        (&t, &open, list(vec![literal("red"), literal("red")])),
        (&t, &open, number.clone()),
        (&t, &bounded(1), number.clone()),
        (&t, &bounded(2), number.clone()),
        (&t, &bounded(3), number.clone()),
        (&bounded(0), &open, list(vec![literal("red")])),
        (&t, &Ty::Bool, number.clone()),
        (&color, &Ty::String, literal("reD")),
        (
            &present,
            &Ty::Unknown,
            Expr::Some(Box::new(literal("reen")), point),
        ),
        (
            &color,
            &Ty::String,
            Expr::Let {
                name: "x".into(),
                value: Box::new(number.clone()),
                body: Box::new(literal("rd")),
                span: point,
            },
        ),
        (
            &color,
            &Ty::String,
            Expr::Ternary(
                Box::new(number.clone()),
                Box::new(literal("red")),
                Box::new(literal("reed")),
                point,
            ),
        ),
        (
            &color,
            &Ty::String,
            Expr::Match {
                subject: Box::new(number.clone()),
                var: "x".into(),
                some: Box::new(literal("blue")),
                none: Box::new(literal("red!")),
                span: point,
            },
        ),
    ] {
        for init in [false, true] {
            let p = finite_input::assignment(init, w, h, &x);
            let msg = if init {
                e::initializer_error("state", w, &x, h)
            } else {
                e::assignment_error("state", w, &x, h)
            };
            let mut clause = if init {
                String::new()
            } else {
                crate::ids::mismatch_hint(w, h)
            };
            clause.push_str(&e::rejection(w, &x));
            record(
                "assignment",
                &p,
                "state",
                &w.to_string(),
                &h.to_string(),
                &clause,
                0,
                msg.as_bytes(),
            );
        }
    }
    for t in [
        &color,
        &open,
        &present,
        &Ty::Action(None),
        &Ty::Action(Some(vec![open.clone(), t.clone()])),
        &Ty::Unknown,
    ] {
        let mut x = tape::Tape::default();
        x.put(t);
        let mut p = vec![4];
        p.extend(x.words.chunks_exact(4).map(|r| r[0]));
        record("finite", &p, "", "", "", "", e::contains(t) as u32, &[]);
    }
    for limit in 0..=3 {
        let w = Ty::BoundedList(Box::new(Ty::Number), limit);
        for count in 0..=4 {
            let x = list(vec![number.clone(); count]);
            let h = Ty::List(Box::new(Ty::Number));
            let ok = e::accepts_write(&w, &x, &h, &scope, &shapes);
            record(
                "finite",
                &[0, 9, 3, count as u32, limit, 1, 8, 0, 0, count as u32, 0],
                "",
                "",
                "",
                "",
                ok as u32,
                &[],
            );
        }
    }
    for w in [&Ty::String, &Ty::Bool, &Ty::Number, &color] {
        for h in [&Ty::String, &Ty::Bool, &Ty::Number, &color] {
            let got = e::accepts_expr(w, &number, h, &scope, &shapes);
            record(
                "admit",
                &[
                    0,
                    tag(w),
                    0,
                    0,
                    0,
                    2 * e::contains(w) as u32,
                    tag(h),
                    0,
                    0,
                    0,
                    0,
                    crate::checks::can_unify(w, h) as u32,
                ],
                "",
                "",
                "",
                "",
                got as u32,
                &[],
            );
        }
    }
}
fn list_cases() {
    use crate::{lists as l, Ref, Scope};
    use contract_syntax::{IdCarrier, UnOp};
    use exact_plan::Stdlib::{self, *};
    let span = Span::point(1, 1);
    let first = Span::point(2, 1);
    let second = Span::point(3, 1);
    let last = Span::point(4, 1);
    let at = Span::point(5, 1);
    let scope = Scope::default();
    let s = Shapes::default();
    let text = |value: &str| Expr::Str(value.into(), first);
    let num = |value| Expr::Number(value, first);
    let boxed = |item| Ty::List(Box::new(item));
    let cap = |item, n| Ty::BoundedList(Box::new(item), n);
    let xs = boxed(Ty::Number);
    let id = Ty::Id("Key".into(), IdCarrier::Number);
    let rec = Ty::Record("R".into());
    let colors = Ty::Enum(vec!["red".into()]);
    let arrow = |params: Vec<&str>, body| Expr::Arrow {
        params: params.into_iter().map(String::from).collect(),
        body: Box::new(body),
        span: second,
    };
    let key = |n: &str, where_| Expr::Ident(n.into(), where_);
    let eval = |f, args: &[Expr], a: &Ty, b: &Ty, s: &Shapes| {
        let mut frame = Scope::default();
        frame.push(vec![
            ("a".into(), Ref::Param(0), a.clone()),
            ("b".into(), Ref::Param(1), b.clone()),
        ]);
        l::infer_call(f, args, span, &frame, s)
    };
    for f in Stdlib::ALL {
        record(
            "op",
            &[],
            f.name(),
            "",
            "",
            "",
            l::is_list_op(f) as u32,
            &[],
        );
    }
    for f in [Map, Filter, SortBy, Join, Range, Flat] {
        for count in [0, 1, 2, 3, 4] {
            let args = vec![num(1.); count];
            let result = eval(f, &args, &Ty::Unknown, &Ty::Unknown, &s);
            let err = result.err().filter(|e| e.id == "type-arity");
            record(
                "list",
                &[0, count as u32, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                f.name(),
                "",
                "",
                "",
                if err.is_some() { 1 } else { 10 },
                err.map_or(String::new(), |e| e.message).as_bytes(),
            );
        }
    }
    for name in ["map", "filter", "sortBy"] {
        for params in [
            None,
            Some(vec![]),
            Some(vec!["x"]),
            Some(vec!["x", "y"]),
            Some(vec!["x", "x"]),
            Some(vec!["x", "y", "z"]),
        ] {
            let args = params.clone().unwrap_or_default();
            let e = if let Some(ps) = &params {
                arrow(ps.clone(), num(1.))
            } else {
                num(1.)
            };
            let (code, msg) = match l::callback(name, &e, Ty::String, &scope) {
                Ok(_) => (args.len() as u32, String::new()),
                Err(e) => (
                    match e.id {
                        "type-argument" => 3,
                        "type-arrow-parameters" => 4,
                        _ => panic!(),
                    },
                    e.message,
                ),
            };
            record(
                "callback",
                &[params.is_some() as u32, args.len() as u32],
                name,
                args.first().unwrap_or(&""),
                args.get(1).unwrap_or(&""),
                "",
                code,
                msg.as_bytes(),
            )
        }
    }
    let pair = |mode: u32, x: &Ty, y: &Ty, r: Option<Ty>| {
        let kind = match r.as_ref() {
            Some(Ty::Unknown) => 1,
            Some(Ty::List(t)) if mode == 1 && **t == Ty::Unknown => 4,
            Some(Ty::List(_)) => 2,
            Some(Ty::BoundedList(..)) => 3,
            None => 0,
            _ => panic!(),
        };
        record(
            "combine",
            &[
                mode,
                tag(x),
                tag(y),
                finite_input::max(x),
                finite_input::max(y),
            ],
            "",
            "",
            "",
            "",
            kind,
            &r.and_then(|t| t.list_maximum()).unwrap_or(0).to_le_bytes(),
        )
    };
    for x in [
        Ty::Unknown,
        Ty::Bool,
        xs.clone(),
        cap(Ty::Number, 0),
        cap(Ty::Number, 1),
        cap(Ty::Number, 3),
        cap(Ty::Number, 65536),
        cap(Ty::Number, u32::MAX - 1),
        cap(Ty::Number, u32::MAX),
    ] {
        for y in [
            Ty::Unknown,
            Ty::Bool,
            xs.clone(),
            cap(Ty::Number, 0),
            cap(Ty::Number, 1),
            cap(Ty::Number, 2),
            cap(Ty::Number, 65536),
            cap(Ty::Number, u32::MAX),
        ] {
            pair(0, &x, &y, x.concatenated(&y));
            let nested = match &x {
                Ty::List(_) => boxed(y.clone()),
                Ty::BoundedList(_, n) => cap(y.clone(), *n),
                _ => x.clone(),
            };
            pair(1, &nested, &y, nested.flattened());
        }
    }
    for value in [
        0.,
        -0.,
        1.,
        -1.,
        0.5,
        1.5,
        4294967296.,
        4503599627370495.5,
        4503599627370496.,
        f64::MAX,
        f64::INFINITY,
        f64::from_bits(0x7ff8000000000001),
    ] {
        for kind in [1, 2] {
            let expr = if kind == 1 {
                num(value)
            } else {
                Expr::Unary(UnOp::Neg, Box::new(num(value)), first)
            };
            let result = eval(Range, &[expr], &Ty::Number, &Ty::Unknown, &s);
            let (code, msg) = match result {
                Ok(t) => {
                    assert_eq!(t, xs);
                    (18, String::new())
                }
                Err(e) => {
                    assert_eq!(e.id, "type-argument");
                    (2, e.message)
                }
            };
            record(
                "list",
                &[
                    1,
                    1,
                    3,
                    12,
                    0,
                    0,
                    0,
                    0,
                    kind,
                    value.to_bits() as u32,
                    (value.to_bits() >> 32) as u32,
                ],
                "range",
                "number",
                "",
                "",
                code,
                msg.as_bytes(),
            );
        }
    }
    let item = |x: &Ty| match x {
        Ty::List(i) | Ty::BoundedList(i, _) => i.as_ref().clone(),
        _ => Ty::Unknown,
    };
    for (f, a, other, stage, success) in [
        (Length, &id, &Ty::Unknown, 1, 15),
        (Length, &Ty::String, &Ty::Unknown, 1, 15),
        (Length, &colors, &Ty::Unknown, 1, 15),
        (Length, &xs, &Ty::Unknown, 1, 15),
        (Length, &Ty::Bool, &Ty::Unknown, 1, 15),
        (Range, &Ty::Bool, &Ty::Unknown, 1, 18),
        (Flat, &xs, &Ty::Unknown, 1, 16),
        (Flat, &Ty::Bool, &Ty::Unknown, 1, 16),
        (Flat, &boxed(xs.clone()), &Ty::Unknown, 1, 16),
        (Map, &Ty::Bool, &Ty::Number, 1, 19),
        (Join, &boxed(rec.clone()), &Ty::String, 1, 12),
        (SortBy, &Ty::Number, &Ty::Bool, 1, 19),
        (Join, &xs, &Ty::Number, 2, 25),
        (Join, &xs, &Ty::String, 2, 25),
        (Concat, &xs, &Ty::String, 2, 20),
        (Concat, &Ty::String, &xs, 2, 20),
        (Concat, &Ty::Bool, &xs, 2, 20),
        (Concat, &xs, &boxed(Ty::Bool), 5, 20),
        (Concat, &xs, &xs, 5, 20),
        (Slice, &xs, &Ty::String, 2, 23),
        (Slice, &colors, &Ty::Number, 2, 25),
        (Slice, &Ty::Bool, &Ty::Number, 2, 23),
        (Slice, &xs, &Ty::Number, 2, 29),
        (Includes, &Ty::String, &Ty::Number, 2, 27),
        (IndexOf, &Ty::String, &Ty::String, 2, 26),
        (Includes, &Ty::Bool, &Ty::Number, 2, 27),
        (Includes, &xs, &Ty::Bool, 5, 27),
        (IndexOf, &boxed(rec.clone()), &rec, 5, 26),
        (Includes, &boxed(id.clone()), &id, 5, 27),
        (Includes, &xs, &Ty::Number, 7, 27),
        (IndexOf, &xs, &Ty::Number, 7, 26),
        (Filter, &xs, &Ty::String, 4, 29),
        (Filter, &xs, &Ty::Number, 4, 29),
        (Filter, &xs, &Ty::Bool, 4, 29),
        (Filter, &xs, &Ty::Option(Box::new(Ty::String)), 4, 29),
        (Filter, &xs, &rec, 4, 29),
        (Filter, &xs, &xs, 4, 29),
        (Map, &xs, &Ty::String, 4, 31),
        (SortBy, &xs, &id, 4, 29),
        (SortBy, &xs, &Ty::Bool, 4, 29),
        (SortBy, &xs, &Ty::Number, 4, 29),
    ] {
        let mut args = vec![key("a", first)];
        if !matches!(f, Length | Flat | Range) {
            args.push(if stage == 4 {
                arrow(vec!["x"], key("b", at))
            } else {
                key("b", second)
            })
        }
        let result = eval(f, &args, a, other, &s);
        let (code, msg) = match result {
            Ok(_) => (success, String::new()),
            Err(e) => {
                let code = if e.id == "type-id-op" {
                    6
                } else if e.span == first {
                    2
                } else if e.span == second {
                    3
                } else if e.span == at {
                    5
                } else if e.span == span {
                    8
                } else {
                    panic!("{e:?}")
                };
                (code, e.message)
            }
        };
        let inner = item(a);
        let unified = if f == Concat {
            a.concatenated(other)
        } else {
            inner.unify(other)
        };
        let flags =
            8 * (&inner == other) as u32 + 16 * crate::checks::can_unify(&Ty::String, other) as u32;
        let aux = if stage == 5 {
            unified.as_ref().unwrap_or(&inner)
        } else {
            &inner
        };
        record(
            "list",
            &[
                stage,
                args.len() as u32,
                tag(a),
                tag(&inner),
                tag(other),
                unified.as_ref().map_or(u32::MAX, tag),
                flags,
                1,
                0,
                0,
                0,
            ],
            f.name(),
            &a.to_string(),
            &other.to_string(),
            &aux.to_string(),
            code,
            msg.as_bytes(),
        );
    }
    for dir in [
        None,
        Some("asc"),
        Some("desc"),
        Some("ASC"),
        Some(""),
        Some("desc "),
    ] {
        let e = dir.map_or_else(|| Expr::Number(1., last), |x| Expr::Str(x.into(), last));
        let args = [key("a", first), arrow(vec!["x"], num(2.)), e];
        let r = eval(SortBy, &args, &xs, &Ty::Unknown, &s);
        let (code, msg) = match r {
            Ok(_) => (29, String::new()),
            Err(e) => {
                assert_eq!(e.span, last);
                (4, e.message)
            }
        };
        record(
            "list",
            &[4, 3, 8, 3, 3, 0, 32 * dir.is_some() as u32, 0, 0, 0, 0],
            "sortBy",
            "number[]",
            "number",
            dir.unwrap_or(""),
            code,
            msg.as_bytes(),
        );
    }
    let mut s = Shapes::default();
    s.map.insert("R".into(), vec![("length".into(), Ty::Bool)]);
    for t in [&rec, &rec, &xs] {
        let r = eval(Length, &[key("a", first)], t, &Ty::Unknown, &s);
        if let Err(e) = r {
            record(
                "list",
                &[8, 1, 8, 3, 0, 0, 0, 0, 0, 0, 0],
                "length",
                "",
                "",
                "",
                8,
                e.message.as_bytes(),
            )
        }
        assert!(s.reads_length_field(span));
    }
    for n in [1, 2, 9, 10] {
        let mut items = vec![num(0.); n];
        items.push(text("not a number"));
        let e = l::literal(&items, |_, x| crate::infer(x, &scope, &s)).unwrap_err();
        record(
            "items",
            &[3, n as u32, (n + 1) as u32, 0],
            "string",
            "number",
            "",
            "",
            5,
            e.message.as_bytes(),
        );
    }
}
