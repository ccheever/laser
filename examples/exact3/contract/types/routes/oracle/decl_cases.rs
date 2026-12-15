#[path = "decl_input.rs"]
mod decl_input;
use contract_syntax::{RouteParamKindAst as Kind, RoutePathParamDecl, RouteQueryParamDecl};
fn app_file() -> contract_syntax::File {
    contract_syntax::parse("type Widget = { x: string }\nenum Shade = Light | Dark\nenum Choice = A | B(n: number)\ncomponent App\n  resource second = fetch() as shape Widget\n  view\n    text \"ok\"\ncomponent Panel\n  view\n    text \"panel\"\n").unwrap()
}
fn basic() -> RoutesDecl {
    let mut home = row("/");
    home.name = "home".into();
    home.tab = true;
    home.component = Some("Panel".into());
    let mut r = row("/post");
    r.component = Some("App".into());
    declaration(vec![home, r])
}
fn field(name: &str, value: Expr) -> Attr {
    Attr {
        name: name.into(),
        value,
        written: true,
        span: Span::point(50, 2),
    }
}
fn exercise_decl(mut file: contract_syntax::File, records: bool) {
    let mut shapes = Shapes::default();
    let mut line = 400;
    let mut span = || {
        line += 1;
        Span::point(line, 2)
    };
    if let Some(r) = &mut file.routes {
        for f in &mut r.fields {
            f.span = span()
        }
        for x in &mut r.rows {
            x.span = span();
            for f in &mut x.fields {
                f.span = span()
            }
            for p in &mut x.path_params {
                p.span = span()
            }
            for p in &mut x.query_params {
                p.span = span()
            }
            if let Some(g) = &mut x.guard {
                g.span = span()
            }
        }
        for rd in &mut r.redirects {
            rd.span = span();
            for p in &mut rd.typed_params {
                p.span = span()
            }
        }
    }
    let mut v = decl_input::Decl::new(&file, &shapes);
    let outcome = routes::declare(&file, &mut shapes);
    let Some(r) = &file.routes else {
        assert!(outcome.is_ok());
        record("declare", &v.p, &v.pool, "", "", "", 0, b"");
        return;
    };
    if file.components.is_empty() {
        let e = outcome.unwrap_err();
        assert_eq!(e.id, "analyze-routes-not-root");
        record(
            "declare",
            &v.p,
            &v.pool,
            "",
            "",
            "",
            1,
            e.message.as_bytes(),
        );
        return;
    }
    let mask =
        r.rows
            .iter()
            .map(|r| {
                r.fields.iter().any(|f| {
                    f.name == "pages" && !routes::is_external_pages_call(&f.value, &shapes)
                }) as u8
            })
            .collect::<Vec<_>>();
    record("declare", &v.p, &v.pool, "", "", "", 2, &mask);
    let mut table = routes::table(r);
    for (item, closed) in table.routes.iter_mut().zip(mask) {
        item.allowed_values = (closed != 0).then(Vec::new);
    }
    if let Err(e) = routes::check_table(r, &table) {
        assert_eq!(outcome.unwrap_err(), e);
        return;
    }
    v.p[0] = 2;
    let mut bytes = vec![];
    let mut site = 0;
    let code = match outcome {
        Ok(()) => 0,
        Err(e) => {
            site = v.sites.iter().position(|s| *s == e.span).unwrap() as u32;
            if e.id == "syntax-unknown-component" {
                let name = r.fields.iter().find(|f| f.span == e.span).unwrap();
                let Expr::Ident(n, _) = &name.value else {
                    unreachable!()
                };
                assert_eq!(file.unknown_component_message(n), e.message);
                bytes.extend(n.as_bytes())
            } else {
                bytes.extend(e.message.as_bytes())
            }
            match e.id {
                "route-shell" => 3,
                "syntax-unknown-component" => 4,
                "route-guard-pending-pure" => 5,
                "route-param-type" => 6,
                "route-split-modal" => 7,
                "route-split-leaf" => 8,
                "route-split-depth" => 9,
                "route-split-width" => 10,
                "route-split-field" => 11,
                "route-split-empty" => 12,
                "route-detents" => 13,
                "route-window-policy" => 14,
                "route-pattern" => 15,
                "route-guard-target" => 16,
                "route-guard-target-params" => 17,
                "route-guard-static-render" => 18,
                "route-guard-cycle" => 19,
                "route-redirect" => 20,
                "type-shape-reserved" => 21,
                _ => panic!("unexpected refusal {e:?}"),
            }
        }
    };
    bytes.extend(site.to_le_bytes());
    let implicit = shapes
        .routes
        .as_ref()
        .is_some_and(|t| t.routes.len() > r.rows.len());
    let flags = u32::from(shapes.route_slot.is_some())
        + 2 * u32::from(shapes.routes.is_some())
        + 4 * u32::from(implicit);
    bytes.extend(flags.to_le_bytes());
    for item in &r.rows {
        let component = item
            .component
            .as_ref()
            .is_some_and(|n| shapes.route_components.contains(n));
        let flags = u32::from(component) + 2 * u32::from(shapes.route_tabs.contains(&item.name));
        bytes.extend(flags.to_le_bytes());
        for kinds in [&shapes.route_param_kinds, &shapes.route_query_kinds] {
            bytes.extend(
                (kinds.keys().filter(|(name, _)| name == &item.name).count() as u32).to_le_bytes(),
            )
        }
    }
    record("declare", &v.p, &v.pool, "", "", "", code, &bytes);
    if records {
        fn ty(t: &Ty) -> String {
            match t {
                Ty::Number => "n".into(),
                Ty::String => "s".into(),
                Ty::Record(r) => format!("@{r}"),
                Ty::List(t) => format!("*{}", &ty(t)[1..]),
                _ => panic!(),
            }
        }
        for (i, n) in ["Router", "Tab", "Entry", "SharedFiles", "Params"]
            .iter()
            .enumerate()
        {
            let fields = &shapes.map[*n];
            let mut text = n.to_string();
            if *n == "Params" {
                let mut names = vec![];
                for (n, t) in fields {
                    assert_eq!(*t, Ty::String);
                    names.extend((n.len() as u32).to_le_bytes());
                    names.extend(n.as_bytes());
                }
                let (p, pool) = table_input::loan(shapes.routes.as_ref().unwrap(), 2, 0);
                record("check_table", &p, &pool, "", "", "", 0, &names);
            } else {
                for (f, t) in fields {
                    write!(text, " {f} {}", ty(t)).unwrap();
                }
            }
            record(
                "record",
                &[i as u32],
                "",
                "",
                "",
                "",
                if *n == "Params" { 2 } else { 1 },
                text.as_bytes(),
            );
        }
        record("record", &[5], "", "", "", "", 0, b"");
    }
}
fn decl_cases() {
    let app = app_file();
    let run = |d: RoutesDecl| {
        let mut f = app.clone();
        f.routes = Some(d);
        exercise_decl(f, false);
    };
    let at = Span::point(20, 4);
    let id = |n: &str| Expr::Ident(n.into(), at);
    let strval = |n: &str| Expr::Str(n.into(), at);
    let num = |n: f64| Expr::Number(n, at);
    exercise_decl(app.clone(), false);
    let mut f = app.clone();
    f.components.clear();
    f.routes = Some(basic());
    exercise_decl(f, false);
    let mut f = app.clone();
    let mut d = basic();
    d.rows[1].pattern = "/post/:id/:user".into();
    f.routes = Some(d);
    exercise_decl(f, true);
    for key in ["shell", "pending", "ignored"] {
        for expr in [num(1.), id("Panel"), id("App"), id("Missing")] {
            let mut d = basic();
            d.fields.push(field(key, expr.clone()));
            run(d);
            let mut d = basic();
            d.rows[1].fields.push(field(key, expr));
            run(d);
        }
    }
    for name in ["Router", "Tab", "Entry", "SharedFiles", "Params", "Other"] {
        let mut f = app.clone();
        f.shapes[0].name = name.into();
        f.routes = Some(basic());
        exercise_decl(f, false);
    }
    for v in ["reuse", "new", "current", "single", "bad"] {
        for e in [id(v), strval(v)] {
            let mut d = basic();
            d.rows[1].fields.push(field("window", e));
            run(d)
        }
    }
    for raw in [
        "",
        " ",
        ",\t\r\n",
        "large",
        "medium",
        "fit-content",
        "0",
        "1",
        "0.5",
        "1e3",
        "-1",
        "1%",
        "0%",
        "100%",
        "101%",
        "large,medium 10%",
        "100.1%",
        "NaN",
        "inf",
        "1\u{b}2",
        "1\u{c}2",
        "2,+3,4.0e-1%",
        "1,other",
    ] {
        for m in [Some("modal"), Some("modal-on-compact"), None] {
            let mut d = basic();
            d.rows[1].presentation = m.map(String::from);
            d.rows[1].fields.push(field("detents", strval(raw)));
            run(d)
        }
    }
    let mut d = basic();
    d.rows[1].presentation = Some("modal".into());
    d.rows[1].fields.push(field("detents", id("large")));
    run(d);
    for url in [
        "/a%41", "/%7e", "/%25", "/%2f", "/%3a/%41", "/x%7E%2f", "/%FF", "/%20", "/%21", "/%23",
        "/%2B", "/%C3%A9",
    ] {
        let mut d = basic();
        d.rows[1].pattern = url.into();
        run(d)
    }
    split_cases(&run);
    edge_cases(&run);
}

fn split_cases(run: &impl Fn(RoutesDecl)) {
    let at = Span::point(2, 2);
    let number = |key: &str, n: f64| field(key, Expr::Number(n, at));
    let split = |depth: usize| {
        let mut d = basic();
        for i in 0..depth {
            if i >= 1 {
                let mut child = row(&format!("/post/{i}"));
                child.name = format!("child{i}");
                d.rows.push(child);
            }
            d.rows[i].split = true;
            d.rows[i + 1].parent = Some(i);
        }
        d
    };
    for n in 0..4 {
        run(split(n))
    }
    let mut d = split(1);
    d.rows[1].presentation = Some("modal".into());
    run(d);
    let mut d = split(1);
    d.rows[0].presentation = Some("fullscreen".into());
    run(d);
    for key in ["width", "minWidth", "minPane", "maxPane", "empty"] {
        let mut d = basic();
        d.rows[1].fields.push(number(key, 1.));
        run(d);
        for value in [
            0.,
            -1.,
            0.1,
            1.,
            319.,
            320.,
            321.,
            599.,
            600.,
            601.,
            4294967295.,
            4294967296.,
            f64::INFINITY,
            f64::NAN,
        ] {
            let mut d = split(1);
            d.rows[0].fields.push(number(key, value));
            run(d);
        }
        for name in ["Panel", "App", "Missing"] {
            let mut d = split(1);
            d.rows[0]
                .fields
                .push(field(key, Expr::Ident(name.into(), at)));
            run(d);
        }
    }
    for (lo, hi) in [
        (320., 320.),
        (321., 320.),
        (321., 400.),
        (200., 319.),
        (200., 320.),
        (320., 321.),
        (319., 321.),
    ] {
        let mut d = split(1);
        d.rows[0]
            .fields
            .extend([number("minPane", lo), number("maxPane", hi)]);
        run(d);
    }
    let mut d = split(3);
    d.rows[1].split = false;
    run(d);
    for m in [279., 280., 281.] {
        let mut d = split(2);
        d.rows[0]
            .fields
            .extend([number("minPane", m), number("maxPane", 400.)]);
        d.rows[1]
            .fields
            .extend([number("minPane", 320.), number("maxPane", 400.)]);
        run(d)
    }
    for m in [599., 600., 639., 640., 641.] {
        let mut d = split(2);
        d.rows[1].fields.extend([
            number("minPane", 320.),
            number("maxPane", 400.),
            number("minWidth", m),
        ]);
        run(d)
    }
}
fn edge_cases(run: &impl Fn(RoutesDecl)) {
    let at = Span::point(3, 1);
    let guard = |n: &str| {
        Some(RouteGuardDecl {
            condition: Expr::Bool(true, at),
            redirect_to: n.into(),
            span: at,
        })
    };
    let query = |name: &str, d: bool| RouteQueryParamDecl {
        name: "q".into(),
        kind: Kind::Enum(name.into()),
        span: at,
        identity: false,
        default_value: d.then(|| "x".into()),
    };
    for name in ["Shade", "Choice", "Missing"] {
        let p = RoutePathParamDecl {
            name: "id".into(),
            kind: Kind::Enum(name.into()),
            span: at,
        };
        let mut d = basic();
        d.rows[1].path_params.push(p.clone());
        run(d);
        for default in [false, true] {
            let mut d = basic();
            d.rows[1].query_params.push(query(name, default));
            run(d.clone());
            d.rows[0].guard = guard("post");
            run(d)
        }
    }
    for target in ["home", "post", "missing"] {
        let mut d = basic();
        d.rows[0].guard = guard(target);
        run(d.clone());
        d.rows[1].guard = guard("home");
        run(d.clone());
        d.rows[1].pattern = "/post/:id".into();
        run(d)
    }
    for kind in ["build", "cached", "request"] {
        let mut d = basic();
        d.rows[0].guard = guard("post");
        d.rows[1].parent = Some(0);
        d.rows[1]
            .fields
            .push(field("render", Expr::Ident(kind.into(), at)));
        run(d);
    }
    let rd = |from: &str, to: &str, status| RouteRedirectDecl {
        from_pattern: from.into(),
        to_route: to.into(),
        status,
        typed_params: vec![],
        span: at,
    };
    for kind in [
        Kind::Text,
        Kind::Enum("Shade".into()),
        Kind::Enum("Choice".into()),
        Kind::Enum("Missing".into()),
    ] {
        let param = RoutePathParamDecl {
            name: "id".into(),
            kind,
            span: at,
        };
        let mut d = basic();
        let mut redirect = rd("/old/:id", "post", 301);
        redirect.typed_params.push(param.clone());
        d.redirects.push(redirect);
        run(d.clone());
        d.redirects[0].to_route = "absent".into();
        run(d);
        let mut d = basic();
        d.rows[1].path_params.push(param);
        d.rows[0].guard = guard("post");
        run(d);
    }
    let mut d = basic();
    let mut next = row("/next");
    next.name = "next".into();
    next.parent = Some(0);
    d.rows[0].guard = guard("post");
    d.rows.push(next);
    run(d.clone());
    d.rows[2].guard = guard("home");
    d.rows[0].guard = None;
    run(d);
    for parent in [None, Some(0), Some(1)] {
        for dest in ["home", "post", "next"] {
            let mut d = basic();
            let mut last = row("/next");
            last.name = "next".into();
            last.parent = parent;
            last.guard = guard(dest);
            d.rows[0].guard = guard("post");
            d.rows.push(last);
            run(d);
        }
    }
    let mut d = basic();
    d.rows[1].notfound = true;
    d.rows[1].pattern.clear();
    d.rows[0].guard = guard("post");
    run(d);
    for status in [0, 300, 301, 302, 303, 306, 307, 308, 309] {
        let mut d = basic();
        d.redirects.push(rd("/a", "home", status));
        run(d)
    }
    for from in [
        "",
        "x",
        "/",
        "/post",
        "/post/",
        "/new",
        "/new/:key",
        "/new/:id",
        "/old/a",
        "/old/:name",
        "/old//other",
    ] {
        let mut d = basic();
        d.redirects.push(rd(from, "post", 302));
        run(d.clone());
        d.rows[1].pattern = "/post/:id".into();
        run(d.clone());
        d.redirects.insert(0, rd("/old/:id", "home", 307));
        run(d);
    }
    for expr in [
        Expr::List(vec![], at),
        Expr::Call("fetch".into(), vec![], at),
    ] {
        let mut d = basic();
        d.rows[1].pattern = "/post/:id".into();
        d.rows[1].fields.push(field("pages", expr));
        d.redirects.push(rd("/post/old", "home", 301));
        run(d)
    }
    let mut d = basic();
    d.redirects.push(rd("/new", "absent", 301));
    run(d);
}
