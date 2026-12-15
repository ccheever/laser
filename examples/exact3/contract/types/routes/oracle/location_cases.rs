#[path = "location_input.rs"]
mod location_input;
fn location_cases() {
    let at = Span::point(2, 3);
    let mut scope = Scope::default();
    scope.push(vec![
        ("b".into(), Ref::Slot(0), Ty::Bool),
        ("x".into(), Ref::Slot(1), Ty::String),
        ("n".into(), Ref::Slot(2), Ty::Number),
    ]);
    let mut s = Shapes::default();
    let id = |n: &str| Expr::Ident(n.into(), at);
    let text = |n: &str| Expr::Str(n.into(), at);
    let raw = |n: &str| TemplatePart::Text(n.into());
    let term = TemplatePart::Expr;
    let run = |s: &Shapes, arg: Expr| {
        let mut v = location_input::Location::new(&arg, s);
        if v.p[0] == 1 {
            v.p[1] = if s.routes.as_ref().unwrap().matches_pattern(v.url).is_some() {
                1
            } else {
                2
            }
        }
        for i in 0..v.requests.len() {
            v.reply(i, crate::infer(v.requests[i].1, &scope, s).ok())
        }
        let (code, msg) = match routes::check_route_location(&arg, &scope, s) {
            Ok(()) => (0, String::new()),
            Err(e) => {
                assert_eq!(e.span, at);
                (
                    match e.id {
                        "route-no-match" => 1,
                        "route-template" => 3,
                        _ => unreachable!(),
                    },
                    e.message,
                )
            }
        };
        record(
            "location",
            &v.p,
            v.url,
            &v.words,
            &v.table,
            "",
            code,
            msg.as_bytes(),
        );
    };
    run(&s, text("/"));
    let mut home = row("/");
    home.name = "home".into();
    let mut fall = row("");
    fall.notfound = true;
    fall.name = "notfound".into();
    s.routes = Some(routes::table(&declaration(vec![
        fall,
        home,
        row("/p/:key"),
    ])));
    for url in ["/", "/p/a", "/p/", "/bad", "?q=x", "/p/é?q#frag"] {
        run(&s, text(url))
    }
    run(&s, id("x"));
    for part in [
        "/",
        "/p/hello",
        "/different/hello",
        "/p/",
        "/p/hi/extra",
        "/p/s p",
        "/p/`",
        "/p/\"",
        "/p/$",
        "/p/\\",
        "/p/\n",
        "/p/\u{7f}",
        "/p/\u{80}",
        "/p/ü",
        "/p/x?foo=1#f",
        "/p/語",
    ] {
        run(&s, Expr::Template(vec![raw(part)], at));
    }
    for e in [
        id("x"),
        id("b"),
        id("n"),
        id("unknown"),
        text("x"),
        text("\""),
        Expr::Number(-1.25, at),
        Expr::Bool(false, at),
        Expr::Member(Box::new(id("x")), "field".into(), at),
        Expr::Call("length".into(), vec![id("x")], at),
        Expr::Call("trim".into(), vec![id("x")], at),
        Expr::Call("replaceAll".into(), vec![id("x"), text("a"), text("b")], at),
        Expr::Call("m".into(), vec![id("x"), id("n")], at),
        Expr::Call("x".into(), vec![], at),
    ] {
        for parts in [
            vec![raw("/p/"), term(e.clone())],
            vec![raw("/p/"), term(e.clone()), raw("?q="), term(id("n"))],
            vec![raw("/p/a#"), term(e.clone())],
            vec![raw("/p/a"), term(e.clone())],
            vec![raw("/p/"), term(e.clone()), raw("z")],
        ] {
            run(&s, Expr::Template(parts, at))
        }
    }
}
