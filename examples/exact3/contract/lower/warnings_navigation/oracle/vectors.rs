use super::*;
use project::Tree;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn words(w: &[u32]) -> String {
    hex(&w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn record(op: u32, a: &Tree, expected: &[LowerError]) {
    let mut d = Vec::new();
    let mut r = Vec::new();
    for e in expected {
        let start = u32::try_from(d.len()).unwrap();
        d.extend(e.id.as_bytes());
        let mid = u32::try_from(d.len()).unwrap();
        d.extend(e.message.as_bytes());
        let s = e.span;
        let index = u32::try_from(a.spans.iter().position(|x| *x == s).unwrap()).unwrap();
        r.extend([
            start,
            mid,
            mid,
            u32::try_from(d.len()).unwrap(),
            s.source_id,
            s.line,
            s.col,
            s.end_col,
            index,
        ]);
    }
    println!(
        "{op}\t{}\t{}\t{}\t{}",
        words(&a.w),
        hex(&a.t),
        words(&r),
        hex(&d)
    );
}
fn element(line: u32, tag: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
    let span = Span::at(line, 3, 7, 9);
    Node::Element {
        tag: tag.into(),
        positional: vec![],
        attrs: attrs
            .iter()
            .enumerate()
            .map(|(j, &(k, v))| Attr {
                name: k.into(),
                value: if v == "?" {
                    Expr::Ident("computed".into(), span)
                } else {
                    Expr::Str(v.into(), span)
                },
                span: Span::at(line, 8 + u32::try_from(j).unwrap(), 9 + u32::try_from(j).unwrap(), 9),
                written: true,
            })
            .collect(),
        children,
        span,
        instance: 0,
    }
}
pub(super) fn run() {
    if std::env::var_os("WN_CHAIN").is_some() {return chains();}
    audit_launch();
    let mut seed = 1038u32;
    for n in 0..23 {
        let mut kids = Vec::new();
        for j in 0..(n % 5) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let rel = [
                "Search",
                "x\x0cSEARCH y",
                "searcher",
                "?",
                "search",
                "foo\u{b}search",
            ][(seed % 6) as usize];
            let mut attrs = vec![("role", "tab"), ("rel", rel)];
            if n != 6 {
                attrs.push(("aria-controls", "x"))
            }
            if n == 11 {
                attrs.push(("role", "?"))
            }
            kids.push(element(j + 4, "button", &attrs, vec![]));
        }
        if n == 8 {
            kids.push(Node::Empty(Span::point(12, 2)))
        }
        let role = if n == 7 {
            "?"
        } else if n == 9 {
            "tab"
        } else {
            "group"
        };
        let list = element(
            1,
            "view",
            &[("role", "tablist")],
            vec![element(2, "row", &[("role", role)], kids)],
        );
        let mut a = Tree::new();
        a.node(&list);
        for (op, f) in [
            (1, tabs::single_tab as fn(&Node, &mut Vec<LowerError>)),
            (2, tabs::search_tab),
        ] {
            let mut out = vec![];
            f(&list, &mut out);
            record(op, &a, &out);
        }
    }
    let file = contract_syntax::parse("component App:\n  view:\n    column\n").unwrap();
    let mut c = contract_types::check(&file, crate::tags::style).unwrap();
    audit_headers(&mut c);
    // A projected root may have no trailing authored declarations.
    let mut bare = contract_types::check(&file, crate::tags::style).unwrap();
    let empty = contract_syntax::File::default();
    bare.file = &empty;
    bare.expanded.root.view.clear();
    check_case(&bare, 9);
    bare.expanded.root.view.push(element(1,"column",&[],vec![]));
    check_case(&bare, 9);
    for (id, tid) in [
        ("back", ""),
        ("Back", ""),
        ("bak", ""),
        ("?", ""),
        ("far", "back"),
        ("far", ""),
    ] {
        c.expanded.root.view = vec![element(
            1,
            "main",
            &[("navigationKey", "root"), ("navigationBack", "back")],
            vec![element(2, "button", &[("id", id), ("testId", tid)], vec![])],
        )];
        check_case(&c, 3);
    }
    let heading = |n| {
        let mut el = element(
            n,
            "text",
            &[("role", "heading"), ("aria-level", "1")],
            vec![],
        );
        if let Node::Element { positional, .. } = &mut el {
            positional.push(Expr::Str(" Héllo\n World ".into(), Span::point(n, 1)))
        }
        el
    };
    let simple = |n, t| element(n, t, &[], vec![]);
    let search = |n| element(n, "input", &[("type", "search")], vec![]);
    let item = |n| element(n, "button", &[("press", "?")], vec![]);
    for children in [
        vec![],
        vec![item(4)],
        vec![element(
            3,
            "view",
            &[("role", "status")],
            vec![element(4, "button", &[("press", "?")], vec![heading(5)])],
        )],
        vec![
            element(3, "view", &[("role", "status")], vec![heading(4)]),
            element(5, "button", &[("press", "?")], vec![heading(6)]),
        ],
        vec![item(4), simple(5, "text")],
        vec![heading(4), heading(5)],
        vec![
            heading(4),
            simple(5, "text"),
            simple(6, "text"),
            simple(7, "button"),
        ],
        vec![search(3), search(4), heading(5), simple(6, "input")],
        vec![element(4, "row", &[], vec![heading(5), item(6)])],
        vec![
            simple(3, "text"),
            heading(4),
            element(5, "box", &[], vec![simple(6, "text")]),
        ],
        vec![element(4, "box", &[("background", "red")], vec![]), item(5)],
        vec![element(
            4,
            "button",
            &[("commandfor", "s"), ("command", "SHOW-modal")],
            vec![],
        )],
        vec![element(4, "view", &[("role", "?")], vec![])],
        vec![
            element(3, "view", &[("role", "tablist")], vec![]),
            element(4, "view", &[("role", "tablist")], vec![]),
            heading(5),
        ],
    ] {
        let header = element(2, "header", &[], children);
        c.expanded.root.view = vec![header.clone(), heading(8)];
        for op in [4, 5, 6] {
            check_case(&c, op)
        }
        for (k, v) in [
            ("display", "none"),
            ("appearance", "none"),
            ("appearance", "?"),
            ("display", "flex"),
        ] {
            c.expanded.root.view = vec![element(1, "main", &[(k, v)], vec![header.clone()])];
            check_case(&c, 4);
            check_case(&c, 6);
        }
    }
    for v in ["none", "?", "auto"] {
        c.expanded.root.view = vec![element(
            1,
            "row",
            &[],
            vec![element(2, "header", &[("appearance", v)], vec![heading(4)])],
        )];
        check_case(&c, 4);
    }
    for key in ["Number", "String"] {
        let typed = |n, name: &str| {
            let mut h = heading(n);
            let span = Span::point(n, 10);
            if let Node::Element { positional, .. } = &mut h {
                *positional = vec![Expr::Typed(
                    Box::new(Expr::Ident("total".into(), span)),
                    contract_syntax::TypeExpr::Named(name.into(), span),
                    span,
                )];
            }
            h
        };
        c.expanded.root.view = vec![
            element(2, "header", &[], vec![typed(3, "Number")]),
            typed(4, key),
        ];
        check_case(&c, 5);
    }
    let e = Expr::Call(
        "test".into(),
        vec![
            Expr::Ident("alpha".into(), Span::point(31, 2)),
            Expr::Ident("beta".into(), Span::point(32, 4)),
            Expr::Ident("alpha".into(), Span::point(33, 2)),
        ],
        Span::point(30, 1),
    );
    let mut t = Tree::new();
    t.expr(&e);
    let mut names = vec![];
    screens::idents(&e, &mut names);
    let ids: Vec<_> = e
        .walk()
        .filter_map(|e| {
            if let Expr::Ident(_, s) = e {
                Some(s)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(names.len(), ids.len());
    record(
        11,
        &t,
        &names
            .into_iter()
            .zip(ids)
            .map(|(message, s)| LowerError {
                id: "",
                message,
                span: *s,
            })
            .collect::<Vec<_>>(),
    );
    // Preserve the already emitted prefix when a later resource panics.
    // Use enough earlier diagnostics to exceed the adapter's first loan.
    let src = format!("{TIME}{APP}  resource lib = saved(time.seed) as shape Time\n  view\n    column\n");
    let file = contract_syntax::parse(&src).unwrap();
    let mut fixture = contract_types::check(&file, crate::tags::style).unwrap();
    let root = &mut fixture.expanded.root;
    let mut r = root.resources.iter().find(|r| r.name=="lib").unwrap().clone();
    for i in 0..6 {
        r.name = format!("lib{i}");
        root.resources.push(r.clone());
    }
    r.identity = Some(2);
    root.resources.push(r);
    let mut prefix = vec![];
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        launch::launch_identity(root, &[], &mut prefix)
    }));
    std::panic::set_hook(hook);
    assert!(result.is_err(), "invalid identity was accepted");
    assert_eq!(prefix.len(), 7);
    assert!(prefix.last().unwrap().message.contains("lib5"));
    let mut pending = false;
    let mut window = false;
    let mut links = false;
    let mut non_action = false;
    for source in include!("programs.rs") {
        let Ok(file) = contract_syntax::parse(source) else {
            continue;
        };
        let Ok(mut checked) = contract_types::check(&file, crate::tags::style) else {
            continue;
        };
        for op in 3..=10 {
            check_case(&checked, op)
        }
        if source.contains("nav = select(push(nav,") {
            let root = &mut checked.expanded.root;
            let select = root.actions.iter().flat_map(|a| &a.body).find_map(|stmt| {
                if let Stmt::Assign {expr, ..} = stmt { Some(expr.clone()) } else { None }
            }).unwrap();
            let actions = std::mem::take(&mut root.actions);
            root.derives.push(Binding {name:"preview".into(), expr:select, span:Span::point(34, 3)});
            check_case(&checked, 10);
            checked.expanded.root.derives.pop();
            checked.expanded.root.actions = actions;
            non_action = true;
        }
        if source.contains("nav = replace(nav, \"/other\")") && source.contains("press=goThere\n") {
            let view = checked.expanded.root.view.clone();
            for child in ["link", "text"] {
                assert!(add_button_child(&mut checked.expanded.root.view, child));
                check_case(&checked, 10);
                checked.expanded.root.view = view.clone();
            }
            links = true;
        }
        let app = &mut checked.expanded.root;
        if !pending && !app.resources.is_empty() && !source.contains("state page =") {
            // Rust slices identity before examining the first argument.
            // The adapter must turn K's refusal into the same panic outcome.
            let r = &mut app.resources[0];
            let original = r.identity;
            r.transient = false;
            r.identity = Some(r.args.len() + 1);
            let hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                launch::launch_identity(app, &[], &mut vec![])
            }));
            std::panic::set_hook(hook);
            assert!(rejected.is_err(), "invalid identity was accepted");
            app.resources[0].transient = true;
            launch::launch_identity(app, &[], &mut vec![]);
            app.resources[0].identity = original;
            app.resources[0].keep = true;
            app.resources[0].transient = false;
            let s = Span::point(123, 9);
            let call = Expr::Call(
                "pending".into(),
                vec![Expr::Ident(app.resources[0].name.clone(), s)],
                s,
            );
            let d = Binding {
                name: "ready".into(),
                expr: Expr::Unary(UnOp::Not, Box::new(call), s),
                span: Span::point(123, 1),
            };
            // A state initializer is outside the pending-resource visitor.
            app.states.push(d.clone());
            check_case(&checked, 8);
            let app = &mut checked.expanded.root;
            app.states.pop();
            app.derives.push(d.clone());
            app.provides.push(d.clone());
            check_case(&checked, 8);
            let app = &mut checked.expanded.root;
            app.derives.pop();
            app.provides.pop();
            let conditional = Node::When {
                tag: 1, cond: d.expr, then: vec![], otherwise: vec![], span: Span::point(122,1),
            };
            app.view = vec![conditional.clone()];
            check_case(&checked, 8);
            checked.expanded.root.view = vec![element(121, "column", &[], vec![conditional])];
            check_case(&checked, 8);
            pending = true;
        } else if !window && checked.file.routes.is_some() && !app.actions.is_empty() {
            let span = Span::point(99, 8);
            app.actions[0].body.push(Stmt::Command {
                name: "openWindow".into(),
                args: vec![],
                span,
            });
            app.tasks.push(contract_syntax::Task {
                name: "pop".into(),
                kind: contract_syntax::TaskKind::After,
                gate: None,
                key: None,
                timer: (Expr::Number(500., span), app.actions[0].name.clone(), span),
                options: vec![],
                span,
            });
            check_case(&checked, 10);
            window = true;
        }
    }
    assert!(pending && window && links && non_action);
}
fn add_button_child(nodes: &mut [Node], kind: &str) -> bool {
    for node in nodes {
        if let Node::Element { tag, children, .. } = node {
            if tag == "button" {
                children.push(element(22, kind, &[], vec![]));
                return true;
            }
        }
        for list in node.child_lists_mut() {
            if add_button_child(list, kind) { return true; }
        }
    }
    false
}

fn labelled(n: u32, tag: &str, text: &str, attrs: &[(&str, &str)]) -> Node {
    let mut node = element(n, tag, attrs, vec![]);
    if let Node::Element { positional, .. } = &mut node {
        positional.push(Expr::Str(text.into(), Span::point(n, 20)));
    }
    node
}

fn audit_headers(c: &mut Checked<'_>) {
    // At exactly seven bytes a glyph contributes to the title row.
    for src in ["symbol", "symbol:", "symbol:x", "symbol!", "Symbol:"] {
        for layout in 0..8 {
            let title = labelled(3, "text", "T", &[("role", "heading")]);
            let image = labelled(4, "image", src, &[]);
            let mut pair = vec![title, image];
            if layout == 1 { pair.reverse(); }
            let row = if layout == 2 {
                element(2, "view", &[("display","flex"),("flex-direction","row")], pair)
            } else {
                element(2, "row", &[], pair)
            };
            let sub = labelled(5, "text", "sub", &[]);
            let mut action = labelled(6, "button", "b", &[]);
            if layout < 4 {
                if let Node::Element { attrs, .. } = &mut action {
                    attrs.push(Attr {
                        name: "press".into(),
                        value: Expr::Ident("flip".into(), Span::point(6, 21)),
                        span: Span::point(6, 15),
                        written: true,
                    });
                }
            }
            let mut body = vec![row, sub, action];
            if layout >= 5 {
                let title = labelled(2, "text", "T", &[("role","heading")]);
                let image = labelled(4, "image", src, &[]);
                let mut pair = vec![image, labelled(5, "text", "sub", &[])];
                if layout == 6 { pair.reverse(); }
                let tag = if layout == 7 { "box" } else { "row" };
                body[0] = title;
                body[1] = element(3, tag, &[], pair);
            }
            if layout == 3 { body.push(labelled(7, "text", "more", &[])); }
            c.expanded.root.view = vec![element(1, "header", &[], body)];
            check_case(c, 5);
        }
    }
    // A disabled button is placed even without a press action. Literal
    // false is the exception. Only the first pressable with a press
    // handler and a nested heading lends that heading to the bar.
    let heading = |n| labelled(n, "text", "T", &[("role","heading")]);
    for disabled in [Some(true), Some(false), None] {
        let mut button = element(2, "button", &[("disabled", "?")], vec![]);
        if let (Some(value), Node::Element { attrs, .. }) = (disabled, &mut button) {
            attrs[0].value = Expr::Bool(value, Span::point(2, 9));
        }
        c.expanded.root.view = vec![element(1,"header",&[],vec![button,heading(3)])];
        check_case(c,5);
    }
    for (tag, attrs) in [("link", vec![]), ("button",vec![("press","?")]),
                         ("view",vec![("role","status")])] {
        for content in [heading(3), labelled(3,"text","badge",&[])] {
            let wrapper = element(2,tag,&attrs,vec![content]);
            c.expanded.root.view = vec![element(1,"header",&[],vec![wrapper,heading(4)])];
            check_case(c,5);
        }
    }
    for tag in ["section","column"] {
        for n in [1.0,2.0] {
            let number = |line, value| {
                let mut node = heading(line);
                if let Node::Element { positional, .. } = &mut node {
                    positional[0] = Expr::Number(value,Span::point(line,9));
                }
                node
            };
            c.expanded.root.view = vec![
                element(1,"header",&[],vec![number(2,1.0)]),
                element(3,tag,&[],vec![number(4,n)]),
            ];
            check_case(c,5);
        }
    }
    for other in [vec![],vec![heading(4)],vec![heading(4),heading(5)]] {
        let branch = Node::When {
            cond: Expr::Ident("active".into(),Span::point(2,4)),
            tag: 1, then: vec![heading(3)], otherwise: other, span: Span::point(2,1),
        };
        c.expanded.root.view = vec![element(1, "header", &[], vec![branch])];
        check_case(c, 6);
    }
    for tag in ["row","section","article","list"] {
        let inner = element(2, tag, &[], vec![element(3, "header", &[], vec![heading(4)])]);
        c.expanded.root.view = vec![element(1, "main", &[], vec![inner])];
        check_case(c, 4);
        check_case(c, 6);
    }
    for ids in [["Back","BACK"],["Back","Back"],["Back","bak"],["bak","backk"]] {
        let kids = ids.iter().enumerate().map(|(i,id)| {
            element(u32::try_from(i).unwrap()+2, "button", &[("id",id)], vec![])
        }).collect();
        c.expanded.root.view = vec![element(1,"main",&[("navigationKey","root"),("navigationBack","back")],kids)];
        check_case(c,3);
    }
    for with_children in [false, true] {
        let kids = if with_children {vec![Node::Children{span: Span::point(2,1)}]} else {vec![]};
        c.expanded.root.view = vec![element(1, "main", &[("navigationKey","root"),("navigationBack","missing")], kids)];
        check_case(c, 3);
    }
}

const TIME: &str = "type Time = {\n  epochAtZero: number,\n  seed: number,\n  utcOffset: number,\n}\n";
const APP: &str = "component App\n  resource time = exactTime() as shape Time\n";
fn audit_launch() {
    let mut functions = String::from("fn f1(t: Time) -> number = t.epochAtZero\n");
    for i in 2..=5 {
        functions.push_str(&format!("fn f{i}(t: Time) -> number = f{}(t)\n", i-1));
    }
    for depth in 1..=5 {
        let src = format!("{TIME}{functions}{APP}  resource lib = saved(f{depth}(time)) as shape Time\n  view\n    column\n");
        let file = contract_syntax::parse(&src).unwrap();
        let checked = contract_types::check(&file, crate::tags::style).unwrap();
        check_case(&checked, 7);
    }
    let src = format!("{TIME}{APP}  resource lib = saved(time.seed + 0) as shape Time\n  view\n    column\n");
    let file = contract_syntax::parse(&src).unwrap();
    let mut checked = contract_types::check(&file, crate::tags::style).unwrap();
    for value in [0.0, -0.0, 1.0] {
        let r = checked.expanded.root.resources.iter_mut().find(|r| r.name=="lib").unwrap();
        let Expr::Binary(_, _, right, _) = &mut r.args[0] else {panic!()};
        **right = Expr::Number(value, Span::point(8, 40));
        check_case(&checked, 7);
    }
}

fn chains() {
    for n in [200, 800, 2000] {
        let mut src = format!("{TIME}{APP}  derive d0 = time\n");
        for j in 1..n {
            src.push_str(&format!("  derive d{j} = d{}\n", j-1));
        }
        src.push_str(&format!("  resource lib = saved(d{}.seed) as shape Time\n  view\n    column\n", n-1));
        let file = contract_syntax::parse(&src).unwrap();
        let checked = contract_types::check(&file, crate::tags::style).unwrap();
        check_case(&checked, 7);
    }
}

fn check_case(c: &Checked<'_>, op: u32) {
    let mut a = Tree::new();
    let mut out = vec![];
    let root = &c.expanded.root;
    match op {
        3 => navigation_back::unnamed(c, &mut out),
        4 => nested_header::nested_header(&root.view, &mut out),
        5 => header_bar::route_header(&root.view, &[], &mut out),
        6 => routeless_header::check(c, &mut out),
        7 => launch::launch_identity(root, &c.file.fns, &mut out),
        8 => launch::keep_gated_by_pending(root, &mut out),
        9 => out = screens::screen_by_state(c),
        10 => out = root_replace::router(c),
        _ => unreachable!(),
    }
    if op == 4 || op == 5 {
        a.list(&root.view)
    } else if op == 7 || op == 8 {
        a.app(root, if op == 7 { &c.file.fns } else { &[] })
    } else {
        a.checked(c, op)
    }
    record(op, &a, &out);
}
