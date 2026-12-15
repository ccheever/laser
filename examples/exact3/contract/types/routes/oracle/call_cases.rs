#[path = "call_input.rs"]
mod call_input;
fn call_cases() {
    use exact_plan::Stdlib;
    let mut scope = Scope::default();
    scope.push(vec![(
        "nav".into(),
        Ref::Slot(0),
        Ty::Record("Router".into()),
    )]);
    let at = Span::point(1, 2);
    let arg = |i: u32| Span::point(i + 10, 4);
    let mut shapes = Shapes::default();
    let t = routes::table(&declaration(vec![row("/")]));
    for f in Stdlib::ALL.iter().copied() {
        let (p, s) = call_input::signature(f, 0, false);
        record(
            "needs_routes",
            &p,
            f.name(),
            &s,
            "",
            "",
            routes::needs_routes(f) as u32,
            b"",
        );
        for on in [false, true] {
            shapes.routes = on.then(|| t.clone());
            let (p, s) = call_input::signature(f, 1, on);
            let e = routes::require_table(f, &shapes, at).err();
            if let Some(x) = &e {
                assert_eq!(x.id, "type-unknown-function");
                assert_eq!(x.span, at)
            }
            record(
                "needs_routes",
                &p,
                f.name(),
                &s,
                "",
                "",
                e.is_some() as u32,
                e.map_or_else(String::new, |x| x.message).as_bytes(),
            );
        }
    }
    let nav = Expr::Ident("nav".into(), at);
    let text = Expr::Str("/".into(), at);
    let list = Expr::List(vec![], at);
    for f in [
        Stdlib::Open,
        Stdlib::Go,
        Stdlib::Reset,
        Stdlib::Replace,
        Stdlib::Push,
        Stdlib::SearchParam,
        Stdlib::Back,
    ] {
        let name = f.name();
        let first = f.params().first().copied().unwrap_or_default();
        for on in [false, true] {
            shapes.routes = on.then(|| t.clone());
            for e in [&nav, &text, &list] {
                for n in 0..4 {
                    let args = vec![e.clone(); n];
                    let kind = if n == 0 {
                        0
                    } else if e == &nav {
                        1
                    } else if e == &list {
                        2
                    } else {
                        3
                    };
                    let mut p = [0, on as u32, n as u32, kind];
                    record(
                        "dispatch",
                        &p,
                        name,
                        first,
                        "",
                        "",
                        routes::value_call(name, &args, &scope, &shapes) as u32,
                        b"",
                    );
                    p[0] = 1;
                    let e = routes::not_the_router(f, &args, &scope, &shapes, at).err();
                    if let Some(x) = &e {
                        assert_eq!(x.id, "type-refused-idiom");
                        assert_eq!(x.span, at)
                    }
                    record(
                        "dispatch",
                        &p,
                        name,
                        first,
                        "",
                        "",
                        e.is_some() as u32,
                        e.map_or_else(String::new, |x| x.message).as_bytes(),
                    );
                }
            }
        }
    }
    for v in [text.clone(), list.clone()] {
        let a = [nav.clone(), v.clone()];
        let e = routes::location(Stdlib::SearchParam, &a, &scope, &shapes).err();
        record(
            "dispatch",
            &[2, 0, 2, (v == text) as u32],
            "searchParam",
            "",
            "",
            "",
            e.is_some() as u32,
            e.map_or_else(String::new, |x| x.message).as_bytes(),
        );
    }
    for on in [false, true] {
        shapes.routes = on.then(|| t.clone());
        for ids in [
            vec![],
            vec![0],
            vec![1],
            vec![2],
            vec![3],
            vec![4],
            vec![2, 2],
            vec![0, 3],
            vec![0, 0],
            vec![2, 0],
            vec![0, 2],
            vec![4, 2],
            vec![0, 2, 2],
            vec![1, 2],
            vec![0, 4],
        ] {
            let args = ids
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let s = arg(i as u32);
                    match n {
                        0 => Expr::Str("/".into(), s),
                        1 => Expr::Number(1., s),
                        2 => Expr::NamedArg("reuse".into(), Box::new(Expr::Bool(true, s)), s),
                        3 => Expr::NamedArg("reuse".into(), Box::new(Expr::Number(1., s)), s),
                        _ => Expr::NamedArg("window".into(), Box::new(Expr::Bool(true, s)), s),
                    }
                })
                .collect::<Vec<_>>();
            let (mut p, keys) = call_input::window(&args, on);
            for (i, n) in ids.iter().enumerate() {
                p[3 * (i + 1)] = match n {
                    0 => 2,
                    2 | 4 => 1,
                    _ => 3,
                };
            }
            let (code, msg) = match routes::check_open_window(&args, &scope, &shapes, at) {
                Ok(()) => (
                    (ids.iter().position(|&id| id == 0).unwrap() as u32 + 1) * 4 + 3,
                    String::new(),
                ),
                Err(e) => {
                    assert_eq!(e.id, "type-open-window");
                    (
                        if e.span == at {
                            1
                        } else {
                            (args.iter().position(|x| x.span() == e.span).unwrap() as u32 + 1) * 4
                                + 2
                        },
                        e.message,
                    )
                }
            };
            record("window", &p, &keys, "", "", "", code, msg.as_bytes());
        }
    }
}
