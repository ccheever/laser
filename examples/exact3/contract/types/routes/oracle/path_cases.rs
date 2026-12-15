#[path = "path_input.rs"]
mod path_input;
fn path_cases() {
    use contract_syntax::RouteParamKindAst as K;
    use routes::PathPart;
    let at = Span::point(1, 1);
    let scope = Scope::default();
    let text = |s: &str, i| Expr::Str(s.into(), Span::point(i, 1));
    let named = |s: &str, e: Expr, i| Expr::NamedArg(s.into(), Box::new(e), Span::point(i, 10));
    let mut f = Shapes::default();
    let mut run = |args: Vec<Expr>, s: &Shapes| {
        let mut p = path_input::Loan::new(&args, s);
        for (i, e) in args.iter().enumerate().skip(1) {
            let t = crate::infer(path_input::value(e), &scope, s).unwrap();
            p.reply(i, &t);
        }
        let mut out = Vec::new();
        let code = match routes::expand_path(&args, at, &scope, s) {
            Ok(parts) => {
                for part in parts {
                    match part {
                        PathPart::Text(t) => {
                            out.push(0);
                            out.extend((t.len() as u32).to_le_bytes());
                            out.extend(t.as_bytes());
                        }
                        PathPart::Segment(v) | PathPart::Query(v) => {
                            let i = args
                                .iter()
                                .position(|e| std::ptr::eq(path_input::value(e), v))
                                .unwrap();
                            out.push(if matches!(part, PathPart::Segment(_)) {
                                1
                            } else {
                                2
                            });
                            out.extend((i as u32).to_le_bytes());
                        }
                    }
                }
                0
            }
            Err(e) => {
                out = e.message.into_bytes();
                if e.id == "route-unknown" {
                    assert_eq!(e.span, at);
                    1
                } else {
                    let i = args
                        .iter()
                        .position(|x| x.span() == e.span || path_input::value(x).span() == e.span)
                        .unwrap();
                    i as u32 * 8
                        + match e.id {
                            "route-query-duplicate" => 2,
                            "route-query-unknown" => 5,
                            "type-argument" if out.starts_with(b"`path()` positional") => 3,
                            "type-argument" => 4,
                            _ => panic!("{}", e.id),
                        }
                }
            }
        };
        record(
            "expand_path",
            &p.p,
            p.name,
            &p.args,
            &p.kinds,
            &p.table,
            code,
            &out,
        );
    };
    let name = text("post", 2);
    run(vec![name.clone()], &f);
    let mut home = row("/");
    home.name = "home".into();
    let mut missing = row("");
    missing.name = "nf".into();
    missing.notfound = true;
    f.routes = Some(routes::table(&declaration(vec![
        home,
        row("/post/:id"),
        missing,
    ])));
    for args in [
        vec![],
        vec![Expr::Bool(false, at)],
        vec![text("home", 2)],
        vec![name.clone()],
        vec![text("nf", 2)],
        vec![text("unknown", 2)],
        vec![name.clone(), text("x", 3), text("y", 4)],
        vec![name.clone(), named("q", text("y", 4), 4), text("x", 5)],
        vec![
            name.clone(),
            text("x", 3),
            named("q", text("a", 4), 4),
            named("q", text("b", 5), 5),
        ],
        vec![name.clone(), text("x", 3), named("y", text("a", 4), 4)],
        vec![
            name.clone(),
            text("x", 3),
            named("_context", text("a", 4), 4),
        ],
    ] {
        run(args, &f)
    }
    for s in ["", ".", "..", "a/b", "é", "%2F"] {
        run(vec![name.clone(), text(s, 3)], &f)
    }
    f.route_tabs.extend(["home".into(), "post".into()]);
    f.route_query_kinds
        .insert(("post".into(), "a".into()), K::Bool);
    f.route_query_kinds
        .insert(("post".into(), "z".into()), K::Text);
    let v = Span::point(4, 1);
    for ty in [
        None,
        Some(K::Text),
        Some(K::SafeInt),
        Some(K::SafeUint),
        Some(K::Bool),
        Some(K::Enum("Kind".into())),
    ] {
        if let Some(t) = ty {
            f.route_param_kinds.insert(("post".into(), "id".into()), t);
        }
        for elem in [
            text("x", 4),
            Expr::Number(1., v),
            Expr::Bool(true, v),
            Expr::List(vec![], v),
        ] {
            run(vec![name.clone(), elem.clone()], &f);
            if f.route_param_kinds.is_empty() {
                for n in ["a", "z", "_context"] {
                    run(
                        vec![name.clone(), text("x", 3), named(n, elem.clone(), 4)],
                        &f,
                    )
                }
                run(
                    vec![
                        name.clone(),
                        text("x", 3),
                        named("z", text("z", 5), 5),
                        named("a", elem, 4),
                    ],
                    &f,
                );
            }
        }
    }

    f.route_param_kinds.clear();
    f.route_query_kinds
        .insert(("post".into(), "id".into()), K::Bool);
    run(
        vec![
            name.clone(),
            text("p", 3),
            named("a", Expr::Bool(true, v), 4),
            named("z", text("end", 5), 5),
        ],
        &f,
    );
    f.route_param_kinds
        .insert(("post".into(), "id".into()), K::Text);
    run(
        vec![name, text("p", 3), named("id", Expr::Bool(true, v), 4)],
        &f,
    );
}
