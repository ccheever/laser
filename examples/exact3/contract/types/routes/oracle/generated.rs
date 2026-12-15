use crate::{routes, stock_pages, ComponentTypes, Scope, Shapes};
use contract_syntax::{Attr, Expr, RouteDecl, Span};
fn row(pattern: &str) -> RouteDecl {
    RouteDecl {
        name: "post".into(),
        pattern: pattern.into(),
        parent: None,
        tab: false,
        notfound: false,
        split: false,
        presentation: None,
        component: None,
        path_params: vec![],
        query_params: vec![],
        guard: None,
        fields: vec![],
        span: Span::point(2, 1),
    }
}
pub fn run() {
    let scope = Scope::default();
    let shapes = Shapes::default();
    let at = Span::point(3, 2);
    let mut seed = 0x5bac0465u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut n = 0;
    for i in 0..1_000_000usize {
        let scalar = char::from(i as u8).to_string();
        let mut pattern = String::new();
        let parts = [
            "/", ":", ":x", "/:", ":a:", ":b/", "/:x/", "x:", "", ":x?", "//", "\n", "%3A", "語",
            &scalar,
        ];
        for _ in 0..next() % 10 {
            pattern.push_str(parts[next() % parts.len()])
        }
        if i % 65536 == 0 {
            pattern.push_str(&"x".repeat(65536))
        }
        let name = [
            "source",
            "path",
            "src",
            "other",
            "exactAccount",
            "formatId",
            "failed",
            "top",
            "t",
            "toString",
            &scalar,
            "",
        ][next() % 12];
        let mut args = vec![];
        for _ in 0..next() % 6 {
            args.push(match next() % 5 {
                0 => Expr::Number(1., at),
                1 => Expr::Bool(true, at),
                2 => Expr::Ident("x".into(), at),
                3 => Expr::List(vec![], at),
                _ => Expr::Str(scalar.clone(), at),
            });
        }
        let e = Expr::Call(name.into(), args, at);
        let field = Attr {
            name: "pages".into(),
            value: e,
            span: at,
            written: true,
        };
        let r = row(&pattern);
        let mut a = ComponentTypes::default();
        let mut b = ComponentTypes::default();
        assert_eq!(
            stock_pages::is_external_pages_call(&field.value, &shapes),
            routes::is_external_pages_call(&field.value, &shapes),
            "case {i} {field:?}"
        );
        let before = stock_pages::pages_source(&r, &field, &mut a, &scope, &shapes);
        let after = routes::pages_source(&r, &field, &mut b, &scope, &shapes);
        assert_eq!(
            (before, a.sources),
            (after, b.sources),
            "case {i} {pattern:?} {field:?}"
        );
        let raw = &[i as u8, 255];
        for f in [
            routes_ffi::ffi::ct_routes_pages,
            routes_ffi::ffi::ct_routes_is_external_pages_call,
        ] {
            assert_eq!(
                f(&[1], raw, b"", b"", b"", &mut []).unwrap() >> 32,
                0xfffffffe
            );
        }
        n += 1;
    }
    assert!(n >= 1_000_000);
    check_routes();
}

fn check_routes() {
    use crate::stock_routes as reference;
    use contract_syntax::{RoutesDecl, TemplatePart};
    let mut seed = 0x87396123u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let at = Span::point(2, 1);
    let mut f = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let mut home = row("/");
    home.name = "home".into();
    let mut post = row("/x/:slug");
    post.presentation = Some("modal".into());
    post.fields.push(Attr {
        name: "detents".into(),
        value: Expr::Str(String::new(), at),
        span: at,
        written: true,
    });
    f.routes = Some(RoutesDecl {
        slot: "nav".into(),
        rows: vec![home, post],
        redirects: vec![],
        fields: vec![],
        span: at,
    });
    let scope = Scope::default();
    let mut shapes = Shapes::default();
    shapes.routes = Some(reference::table(f.routes.as_ref().unwrap()));
    let mut count = 0;
    for i in 0..1_000_000usize {
        let scalar = char::from(i as u8).to_string();
        let pieces = [
            "%41", "%2F", "%2f", "%2B", "%", "%xx", "%00", "%A1", "/", "a", ":x", "?", "\r", "\n",
            "\"", "`", "$", "語", " ", ".", "..", &scalar,
        ];
        let mut path = String::from("/x/");
        for _ in 0..next() % 7 {
            path.push_str(pieces[next() % pieces.len()]);
        }
        let words = [
            "large",
            "medium",
            "fit-content",
            "0",
            "-1",
            "5",
            "01",
            "+",
            ".1",
            "1.0",
            "5e-324",
            "1e-325",
            "1e+309",
            "100",
            "100.1",
            "%",
            "-0.3",
            "NaN",
            "-inf",
            "1%",
            "100%",
            "",
            ",",
            " ",
            "\t",
            "\n",
            "\r",
            "\u{b}",
            "\u{c}",
            &scalar,
        ];
        let mut detents = String::new();
        for _ in 0..next() % 9 {
            detents.push_str(words[next() % words.len()]);
        }
        if i % 65536 == 0 {
            detents.push_str(&"1".repeat(65536))
        }
        let row = &mut f.routes.as_mut().unwrap().rows[1];
        row.pattern = if i % 2 == 0 {
            "/x/:slug".into()
        } else {
            path.clone()
        };
        row.fields[0].value = Expr::Str(detents.clone(), at);
        let mut a = Shapes::default();
        let mut b = Shapes::default();
        let before = reference::declare(&f, &mut a);
        let after = routes::declare(&f, &mut b);
        assert_eq!(
            (before, a.route_slot, a.routes, a.map),
            (after, b.route_slot, b.routes, b.map),
            "declaration {i} {path:?} {detents:?}"
        );
        let e = Expr::Str(path.clone(), at);
        assert_eq!(
            reference::check_route_location(&e, &scope, &shapes),
            routes::check_route_location(&e, &scope, &shapes),
            "location {i} {path:?}"
        );
        let suffix = pieces[next() % pieces.len()];
        let tpl = Expr::Template(
            vec![
                TemplatePart::Text(path.clone()),
                TemplatePart::Expr(Expr::Str(scalar.clone(), at)),
                TemplatePart::Text(suffix.to_string()),
            ],
            at,
        );
        assert_eq!(
            reference::check_route_location(&tpl, &scope, &shapes),
            routes::check_route_location(&tpl, &scope, &shapes),
            "template {i} {tpl:?}"
        );
        let args = [Expr::Str("post".into(), at), Expr::Str(suffix.into(), at)];
        macro_rules! parts {
            ($m:ident) => {
                $m::expand_path(&args, at, &scope, &shapes).map(|v| {
                    v.into_iter()
                        .map(|item| match item {
                            $m::PathPart::Text(t) => (0, t),
                            $m::PathPart::Segment(e) => (1, format!("{e:?}")),
                            $m::PathPart::Query(e) => (2, format!("{e:?}")),
                        })
                        .collect::<Vec<_>>()
                })
            };
        }
        assert_eq!(parts!(reference), parts!(routes), "path {i} {args:?}");
        count += 1;
    }
    println!("{count}");
}
