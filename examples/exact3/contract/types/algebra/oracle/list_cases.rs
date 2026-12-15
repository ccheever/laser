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
