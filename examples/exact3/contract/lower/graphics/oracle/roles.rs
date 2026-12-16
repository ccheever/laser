include!("graphics_catalog.rs");
use crate::symbols;
use exact_kernel_style::generated::{symbol, SYMBOL_ROLES};
fn collect(e: &Expr, cx: &mut LowerCx, prior: bool) {
    let mut g = Projection::default();
    g.expr(e);
    let (data, cat) = catalog(cx);
    cx.icons_used.clear();
    cx.icons_computed = false;
    let rewritten = symbols::roles(cx, e);
    let spans = |expr: &Expr| {
        g.refs
            .iter()
            .position(|x| x.is_some_and(|a| a.span() == expr.span()))
            .unwrap()
            * 6
    };
    let mut replacements = vec![];
    fn edits(
        original: &Expr,
        answer: &Expr,
        ids: &dyn Fn(&Expr) -> usize,
        results: &mut Vec<(usize, String)>,
    ) {
        match (original, answer) {
            (Expr::Ternary(_, a, b, _), Expr::Ternary(_, c, d, _)) => {
                edits(a, c, ids, results);
                edits(b, d, ids, results)
            }
            (_, Expr::Str(s, _)) if original != answer => results.push((ids(original), s.clone())),
            _ => assert_eq!(original, answer),
        }
    }
    if let Some(answer) = rewritten.as_ref() {
        edits(e, answer, &spans, &mut replacements)
    }
    let mut platform = vec![];
    if prior {
        platform.push(crate::LowerError {
            id: "lower-symbol-platform",
            message: String::new(),
            span: loc(0),
        })
    }
    let aliases = symbols::image_source(cx, e, &mut platform);
    let mut lint = aliases
        .into_iter()
        .chain(platform.into_iter().skip(prior as usize))
        .map(|w| {
            let index = g
                .refs
                .iter()
                .position(|x| x.is_some_and(|a| a.span() == w.span))
                .unwrap()
                * 6;
            (
                index,
                if w.id == "lower-symbol-alias" {
                    3
                } else {
                    assert_eq!(w.id, "lower-symbol-platform");
                    4
                },
                w.message,
            )
        })
        .collect::<Vec<_>>();
    lint.sort_by_key(|x| x.0);
    let refused = symbols::check(cx, e, loc(90)).err().map(|w| {
        assert_eq!(w.id, "lower-attr-value");
        assert_eq!(w.span, loc(90));
        w.message
    });
    let literals = symbols::literals(e);
    let folded = if let Expr::Template(parts, _) = e {
        symbols::constant(parts)
    } else {
        None
    };
    let used: Vec<_> = cx
        .icons_used
        .iter()
        .map(|n| 11 * cx.icons.iter().position(|a| a.name == *n).unwrap())
        .collect();
    println!(
        "VECTOR {}",
        json!([
            "symbols",
            g.text,
            g.e,
            data,
            cat,
            prior,
            replacements,
            used,
            cx.icons_computed,
            lint,
            refused,
            literals,
            folded
        ])
    );
}

#[test]
fn role_directory() {
    for role in SYMBOL_ROLES {
        let sf = symbol(role).unwrap().0;
        let name = symbols::role_by_apple_name(sf).unwrap();
        println!(
            "VECTOR {}",
            json!([
                "apple",
                sf,
                SYMBOL_ROLES.iter().position(|r| *r == name).unwrap()
            ])
        );
    }
    for sf in [
        "",
        "unknown",
        "gear",
        "gear-shape",
        "chevron-backward",
        "🍎",
    ] {
        let index = symbols::role_by_apple_name(sf)
            .map(|name| SYMBOL_ROLES.iter().position(|r| *r == name).unwrap());
        println!("VECTOR {}", json!(["apple", sf, index]));
    }
}

#[test]
fn roles() {
    let mut cx = LowerCx::default();
    cx.icons_refused.push("bad".into());
    for targets in [vec!["ios"], vec!["android", "macos", "linux", "web"]] {
        cx.targets = targets
            .iter()
            .map(|&t| crate::icons::Target {
                name: t.into(),
                from: vec!["app.json".into(), t.into()],
            })
            .collect();
        for prior in [false, true] {
            for s in [
                "file",
                "symbol:",
                "symbol:sf/",
                "symbol:gear",
                "symbol:back",
                "symbol:sf/back",
                "symbol:sf/gearshape",
                "symbol:sf/does.not.exist",
                "symbol:chevron-backward",
                "symbol:icon|x",
                "symbol:bad",
                "symbol:serach",
                "symbol:BACK",
                "symbol:b#",
                "symbol:🍎",
                "symbol:ba",
                "symbol:gearshapex",
                // DEL is ASCII: one edit from a role. A non-ASCII letter is
                // two bytes and so never one edit.
                "symbol:bac\u{7f}",
                "symbol:b\u{e4}ck",
            ] {
                collect(&icon(s), &mut cx, prior);
            }
        }
    }
    cx.icons.push(crate::icons::Resolved {
        name: "icon.test".into(),
        sf: "gearshape".into(),
        view_box: "0 0 1 1".into(),
        path: "M0".into(),
        svg: "a.svg".into(),
    });
    for name in ["icon.test", "sf/gearshape", "sf/other.name", "sf/add"] {
        collect(&icon(&format!("symbol:{name}")), &mut cx, false);
    }
    // A template with no parts, or one that starts with an expression,
    // is computed; so is a template beside literal text.
    collect(&Expr::Template(vec![], loc(3)), &mut cx, false);
    collect(
        &Expr::Template(
            vec![
                TemplatePart::Expr(Expr::Ident("computed".into(), loc(1))),
                TemplatePart::Text("https://".into()),
            ],
            loc(3),
        ),
        &mut cx,
        false,
    );
    // An icon may be named by the empty string; `symbol:` then names it.
    cx.icons.push(crate::icons::Resolved {
        name: "".into(),
        sf: "circle".into(),
        view_box: "0 0 1 1".into(),
        path: "M0".into(),
        svg: "b.svg".into(),
    });
    collect(&icon("symbol:"), &mut cx, false);
    cx.icons.pop();
    for name in ["sy", "symbol:", "zzz", ""] {
        for v in [icon("gear"), Expr::Ident("computed".into(), loc(1))] {
            let nested = Expr::Template(vec![TemplatePart::Expr(v)], loc(2));
            let t = Expr::Template(
                vec![TemplatePart::Text(name.into()), TemplatePart::Expr(nested)],
                loc(3),
            );
            collect(&t, &mut cx, false)
        }
    }
    for (a, b) in [
        ("symbol:gear", "symbol:sf/gearshape"),
        ("symbol:sf/x.y", "symbol:sf/z"),
        ("symbol:serach", "symbol:BAD"),
        ("symbol:icon.test", "symbol:icon.test"),
    ] {
        let t = Expr::Ternary(
            Box::new(icon("cond")),
            Box::new(Expr::Str(a.into(), loc(1))),
            Box::new(Expr::Str(b.into(), loc(2))),
            loc(3),
        );
        collect(&t, &mut cx, false);
    }
}
