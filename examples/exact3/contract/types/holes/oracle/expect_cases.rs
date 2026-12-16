pub(crate) fn expect_cases() {
    use crate::harvest::{record, site};
    use crate::ho_input::tag;
    let file = contract_syntax::parse("component App:\n  view:\n    text(\"hi\")\n").unwrap();
    let mut types = Types::default();
    types.shapes.map.insert(
        "Box".into(),
        vec![("field".into(), Ty::Record("Widget".into()))],
    );
    types
        .shapes
        .fns
        .insert("fn1".into(), (vec![Ty::Record("Widget".into())], Ty::Bool));
    let mut s = Scope::default();
    s.push(vec![
        ("w".into(), Ref::Local(0), Ty::Record("User".into())),
        (
            "list".into(),
            Ref::Local(0),
            Ty::List(Box::new(Ty::Record("Item".into()))),
        ),
        (
            "run".into(),
            Ref::Action(0),
            Ty::Action(Some(vec![Ty::Record("Widget".into())])),
        ),
    ]);
    types
        .shapes
        .map
        .insert("Open".into(), vec![("key".into(), Ty::Unknown)]);
    s.push(vec![(
        "bounded".into(),
        Ref::Local(3),
        Ty::BoundedList(Box::new(Ty::Record("Item".into())), 2),
    )]);
    for styled in [false, true] {
        types.shapes.style_attr = styled.then_some((|_: &str| true) as fn(&str) -> bool);
        let mut holes = Default::default();
        let w = HoleWalker {
            file: &file,
            types: &types,
            holes: &mut holes,
        };
        for key in payload::HANDLERS.iter().copied().chain([
            "",
            "disabled",
            "checked",
            "selected",
            "open",
            "hidden",
            "virtualized",
            "a11y-merge",
            "aria-hidden",
            "aria-selected",
            "aria-expanded",
            "aria-pressed",
            "aria-disabled",
            "aria-current",
            "loop",
            "muted",
            "autoplay",
            "controls",
            "min",
            "max",
            "step",
            "tabindex",
            "columns",
            "rows",
            "line-clamp",
            "value",
            "style",
            "maxi",
            "|",
        ]) {
            for ctrl in ["meter", "progress", "checkbox"] {
                let got = w.attr_expected(ctrl, key);
                let k = match got {
                    Expected::ActionFor { event, control } => {
                        assert_eq!(event, key);
                        assert_eq!(control.as_deref(), Some(ctrl));
                        7
                    }
                    Expected::StyleValue => 3,
                    Expected::Ty(Ty::Bool) => 5,
                    Expected::Ty(Ty::Number) => 1,
                    Expected::Ty(Ty::String) => 4,
                    _ => panic!(),
                };
                record(
                    "attr",
                    &[payload::HANDLERS.contains(&key) as u32, styled as u32],
                    ctrl,
                    key,
                    "",
                    "",
                    k,
                    &[],
                );
            }
        }
    }
    let sp = site(10);
    let h = Expr::Hole(sp);
    let at = site(11);
    let var = |name: &str| Expr::Ident(name.into(), at);
    let item = Ty::Record("Elt".into());
    for parent in [
        None,
        Some(Ty::Number),
        Some(Ty::String),
        Some(Ty::Bool),
        Some(Ty::Option(Box::new(item.clone()))),
        Some(Ty::List(Box::new(item.clone()))),
        Some(Ty::BoundedList(Box::new(item.clone()), 4)),
    ] {
        let exp = parent
            .clone()
            .map(Expected::Ty)
            .unwrap_or(Expected::ViewNode);
        let kind = parent.as_ref().map(tag).unwrap_or(12);
        let run = |x: Expr| {
            let mut holes = Default::default();
            let mut w = HoleWalker {
                file: &file,
                types: &types,
                holes: &mut holes,
            };
            w.check_expr(&x, &exp, "ctx", &s, None);
            w.probe(sp)
        };
        if kind == 12 {
            let num = Expr::Number(12., at);
            for (receiver, t) in [
                (num.clone(), 3),
                (Expr::Str("abc".into(), at), 4),
                (var("bounded"), 9),
            ] {
                let r = run(Expr::Call("includes".into(), vec![receiver, h.clone()], at));
                let code = match r.expected.as_str() {
                    "any" => 0,
                    "string" => 3,
                    "Item" => 13,
                    x => panic!("{x}"),
                };
                record(
                    "call",
                    &[1, 0, 0, 0, 0, 1, 2, 0, 12, t, 12, 0, 0],
                    "includes",
                    "arg",
                    "",
                    "",
                    code,
                    r.context.as_bytes(),
                );
            }
            let mapped = Expr::Call(
                "map".into(),
                vec![
                    var("list"),
                    Expr::Arrow {
                        params: vec!["k".into()],
                        body: Box::new(h.clone()),
                        span: at,
                    },
                ],
                at,
            );
            for (needle, t) in [(num.clone(), 3), (var("missing"), 12)] {
                let r = run(Expr::Call(
                    "includes".into(),
                    vec![mapped.clone(), needle],
                    at,
                ));
                let code = match r.expected.as_str() {
                    "any" => 0,
                    "number" => 12,
                    x => panic!("{x}"),
                };
                assert_eq!(r.context, "map callback");
                record(
                    "call",
                    &[1, 0, 0, 0, 0, 0, 2, 0, 12, t, 12, 0, 1],
                    "includes",
                    "arg",
                    "",
                    "",
                    code,
                    b"includes receiver",
                );
            }
            let named = |x: Expr| Expr::NamedArg("key".into(), Box::new(x), at);
            for args in [
                vec![h.clone()],
                vec![named(h.clone())],
                vec![h.clone(), named(num)],
            ] {
                let label = matches!(&args[0], Expr::NamedArg(..));
                let n = args.len() as u32;
                let r = run(Expr::Call("Open".into(), args, at));
                let code = match r.expected.as_str() {
                    "?" => 10,
                    "Open" => 11,
                    x => panic!("{x}"),
                };
                record(
                    "call",
                    &[
                        1,
                        1,
                        0,
                        (n == 2 || label) as u32,
                        label as u32,
                        0,
                        n,
                        0,
                        12,
                        12,
                        12,
                        (n == 1) as u32,
                        0,
                    ],
                    "Open",
                    "key",
                    "",
                    "",
                    code,
                    r.context.as_bytes(),
                );
            }
            let mut holes = Default::default();
            let mut w = HoleWalker {
                file: &file,
                types: &types,
                holes: &mut holes,
            };
            w.check_stmts(
                &[Stmt::Command {
                    name: "run".into(),
                    args: vec![h.clone()],
                    span: at,
                }],
                &s,
                &file.components[0],
            );
            let r = w.probe(sp);
            assert_eq!(r.expected, "Widget");
            record(
                "call",
                &[0, 0, 0, 0, 0, 0, 1, 0, 12, 12, 10, 0, 0],
                "run",
                "arg",
                "",
                "",
                10,
                r.context.as_bytes(),
            );
        }
        let check = |op: u32, v: &[u32], x: Expr| {
            let mut p = vec![op, kind];
            p.extend(v);
            let got = run(x);
            let value = match got.expected.as_str() {
                "any" => 0,
                "number | string" => 4,
                "option<T>" => 6,
                "Elt" => 9,
                "User" => 10 + v.iter().position(|&t| t == 10).unwrap() as u32,
                t if t == exp.describe() && op != 1 && op != 2 => 8,
                "number" => 1,
                "bool" => 2,
                other => panic!("{other} op={op}"),
            };
            record("expect", &p, "", "", "", "", value, &[])
        };
        let boxed = || Box::new(h.clone());
        check(0, &[], Expr::Member(boxed(), "m".into(), at));
        check(1, &[], Expr::Unary(UnOp::Neg, boxed(), at));
        check(2, &[], Expr::Unary(UnOp::Not, boxed(), at));
        check(3, &[], Expr::Some(boxed(), at));
        check(
            4,
            &[12, 12, 10],
            Expr::List(vec![h.clone(), var("missing"), var("w")], at),
        );
        check(4, &[12], Expr::List(vec![h.clone()], at));
        for (other, t) in [(var("w"), 10), (var("missing"), 12)] {
            for (op, bin) in [(5, BinOp::Add), (6, BinOp::Lt), (7, BinOp::Eq)] {
                check(
                    op,
                    &[t],
                    Expr::Binary(bin, boxed(), Box::new(other.clone()), at),
                );
            }
            check(
                8,
                &[t],
                Expr::Ternary(
                    Box::new(Expr::Bool(true, at)),
                    boxed(),
                    Box::new(other.clone()),
                    at,
                ),
            );
            check(
                9,
                &[12, t],
                Expr::Match {
                    subject: Box::new(var("none")),
                    var: "x".into(),
                    some: boxed(),
                    none: Box::new(other),
                    span: at,
                },
            );
        }
        check(
            10,
            &[],
            Expr::Template(vec![TemplatePart::Expr(h.clone())], at),
        );
        check(
            11,
            &[],
            Expr::Match {
                subject: boxed(),
                var: "x".into(),
                some: Box::new(var("w")),
                none: Box::new(var("w")),
                span: at,
            },
        );
        check(12, &[], Expr::NamedArg("a".into(), boxed(), at));
        for name in [
            "Box",
            "fn1",
            "map",
            "filter",
            "find",
            "some",
            "every",
            "sortBy",
            "at",
            "includes",
            "min",
            "max",
            "floor",
            "ceil",
            "round",
            "toFixed",
            "trim",
            "toLowerCase",
            "toUpperCase",
            "parseNumber",
            "startsWith",
            "endsWith",
            "split",
            "replaceAll",
            "run",
            "whatever",
        ] {
            for count in 1..=3 {
                for i in 0..count {
                    if kind != 12 && !matches!(name, "map" | "filter" | "includes") {
                        continue;
                    }
                    for arrow in [false, true] {
                        if arrow
                            && !(count >= 2
                                && i == 1
                                && matches!(
                                    name,
                                    "map" | "filter" | "find" | "some" | "every" | "sortBy"
                                ))
                        {
                            continue;
                        }
                        let mut args = vec![var("list"); count];
                        args[i] = if arrow {
                            Expr::Arrow {
                                params: vec!["k".into(), "idx".into()],
                                body: boxed(),
                                span: at,
                            }
                        } else {
                            h.clone()
                        };
                        let r = run(Expr::Call(name.into(), args, at));
                        let target = i == 0 && matches!(name, "Box" | "fn1" | "run");
                        let p = [
                            1,
                            (name == "Box") as u32,
                            (name == "fn1") as u32,
                            0,
                            0,
                            i as u32,
                            count as u32,
                            arrow as u32,
                            kind,
                            8,
                            if target { 10 } else { 12 },
                            target as u32,
                            0,
                        ];
                        let mut k = match r.expected.as_str() {
                            "any" => 0,
                            "number" => 1,
                            "bool" => 2,
                            "string" => 3,
                            "number | string" => 4,
                            "T[]" => 5,
                            "Elt" => 9,
                            "Widget" => 10,
                            "Item" => 13,
                            t => panic!("{name} {t}"),
                        };
                        if r.in_scope.iter().any(|(k, _)| k == "idx") {
                            k += 16
                        }
                        record(
                            "call",
                            &p,
                            name,
                            if name == "Box" && i == 0 {
                                "field"
                            } else {
                                "arg"
                            },
                            "",
                            "",
                            k,
                            r.context.as_bytes(),
                        );
                    }
                }
            }
        }
    }
}
