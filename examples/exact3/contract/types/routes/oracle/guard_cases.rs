#[path = "guard_input.rs"]
mod guard_input;
use crate::{Sink, Types};
use contract_syntax::{Node, RouteGuardDecl, RouteRedirectDecl, TemplatePart};

fn guards() {
    let mut file=contract_syntax::parse("type Page = { end: string?, count: number }\ncomponent App\n  resource feed = fetch(cursor)\n    pages cursor: string\n    next page => page.end\n    limit 4\n    as shape Page\n  resource second = fetch() as shape Page\n  view\n    text \"ok\"\n").unwrap();
    let mut scope = Scope::default();
    for n in ["feed", "second", "nav", "Page"] {
        scope.push(vec![(n.to_owned(), Ref::Slot(0), Ty::Bool)]);
    }
    let at = Span::point(8, 6);
    let mut decl = declaration(vec![row("/")]);
    decl.redirects.push(RouteRedirectDecl {
        from_pattern: "/old".into(),
        typed_params: vec![],
        to_route: "post".into(),
        status: 302,
        span: at,
    });
    let mut types = Types::default();
    types.shapes.routes = Some(routes::table(&decl));
    file.routes = Some(decl.clone());
    let id = |s: &str| Expr::Ident(s.into(), at);
    let text = |s: &str| Expr::Str(s.into(), at);
    let tap = |p: &[u32], b: &str, c: &str, code: u32, msg: &str| {
        record("guard", p, "post", b, c, "", code, msg.as_bytes())
    };
    for e in [
        id("feed"),
        id("second"),
        id("nav"),
        id("Page"),
        id("missing"),
        Expr::Bool(true, at),
        Expr::Number(1., at),
        text("test"),
    ] {
        file.routes.as_mut().unwrap().rows[0].guard = Some(RouteGuardDecl {
            condition: e.clone(),
            redirect_to: "home".into(),
            span: at,
        });
        let mut sink = Sink::default();
        routes::check_route_guards(&file, &scope, &types, &mut sink);
        let mut count = 0;
        if let Expr::Ident(n, _) = &e {
            let (p, s) = guard_input::roots(&file);
            if let Some(err) = sink
                .errors
                .iter()
                .find(|x| x.id == "type-route-guard-scope")
            {
                tap(&p, n, &s, 1, &err.message);
                count += 1
            } else {
                tap(&p, n, &s, 0, "")
            }
        }
        if count == 0 {
            let t = crate::infer(&e, &scope, &types.shapes).unwrap();
            let ty = format!("{t:?}");
            if let Some(err) = sink.errors.iter().find(|x| x.id == "type-route-guard-bool") {
                tap(&[1, 0, 2], &ty, "", 2, &err.message);
                count += 1
            } else {
                tap(&[1, 0, 1], &ty, "", 0, "")
            }
        }
        for n in contract_syntax::inline::routes::guard_root_resources(&file, &e) {
            let (p, s) = guard_input::resources(&file);
            if let Some(err) = sink
                .errors
                .iter()
                .find(|x| x.id == "route-guard-resource-shape")
            {
                tap(&p, &n, &s, 3, &err.message);
                count += 1
            } else {
                tap(&p, &n, &s, 0, "")
            }
        }
        assert_eq!(count, sink.errors.len(), "{:?}", sink.errors);
    }
    let win = |name: &str, value: Expr| Attr {
        name: name.to_string(),
        value,
        span: at,
        written: true,
    };
    let mut links = vec![];
    for value in [
        text("auto"),
        text("reuse"),
        text("new"),
        text("other"),
        id("auto"),
    ] {
        links.push(vec![win("window", value.clone())]);
        links.push(vec![
            win("target", text("here")),
            win("window", value.clone()),
        ]);
        links.push(vec![
            win("window", value.clone()),
            win("target", text("here")),
        ]);
        links.push(vec![
            win("window", value.clone()),
            win("window", text("bad")),
        ]);
    }
    for url in [
        "",
        "/",
        "/x",
        "//a",
        "/\\b",
        "/old",
        "/p?q",
        "./x",
        "https://test.example/a",
    ] {
        links.push(vec![win("href", text(url))]);
        links.push(vec![win("window", text("bad")), win("href", text(url))]);
    }
    for first in ["/", "//", "/\\", "text", "", "/a?", "/a#", "/a/"] {
        for suffix in ["", "?", "#"] {
            let parts = vec![
                TemplatePart::Text(first.into()),
                TemplatePart::Text(suffix.into()),
                TemplatePart::Expr(id("nav")),
            ];
            links.push(vec![win("href", Expr::Template(parts, at))]);
        }
    }
    for tag in ["link", "text"] {
        for attrs in &links {
            file.components[0].view = vec![Node::Element {
                tag: tag.into(),
                positional: vec![],
                attrs: attrs.clone(),
                children: vec![],
                span: at,
                instance: 0,
            }];
            for present in [false, true] {
                file.routes = present.then(|| decl.clone());
                let mut sink = Sink::default();
                routes::check_route_guards(&file, &scope, &types, &mut sink);
                let (p, s) = guard_input::attrs(attrs, present, true);
                let mut errs = sink.errors.iter().peekable();
                if errs.peek().is_some_and(|e| e.id == "type-link-window") {
                    let i = attrs.iter().position(|x| x.name == "window").unwrap();
                    record(
                        "link",
                        &p,
                        tag,
                        &s,
                        "",
                        "",
                        i as u32 + 1,
                        errs.next().unwrap().message.as_bytes(),
                    );
                } else {
                    record("link", &p, tag, &s, "", "", 0, b"")
                }
                if tag == "link" {
                    if let Some(h) = attrs.iter().find(|x| x.name == "href") {
                        match &h.value {
                            Expr::Str(url, _) => {
                                let hit = types
                                    .shapes
                                    .routes
                                    .as_ref()
                                    .unwrap()
                                    .matches_pattern(url)
                                    .is_some()
                                    || (present && url == "/old");
                                let p = [2, if hit { 1 } else { 2 }];
                                if let Some(e) = errs.next() {
                                    assert_eq!(e.id, "type-link-href");
                                    record("link", &p, url, "", "", "", 1, e.message.as_bytes())
                                } else {
                                    record("link", &p, url, "", "", "", 0, b"")
                                }
                            }
                            Expr::Template(t, _) => {
                                let (p, s) = guard_input::parts(t);
                                let hit = errs.next().map(|e| e.id);
                                if let Some(id) = hit {
                                    assert_eq!(id, "route-template")
                                }
                                record("link", &p, &s, "", "", "", hit.is_some() as u32, b"")
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                assert!(errs.next().is_none());
            }
        }
    }
}
