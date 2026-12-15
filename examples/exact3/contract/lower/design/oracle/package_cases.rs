#[test]
fn design_package_vectors() {
    use crate::theme::packages::*;
    let names = ["", "p", "p/", "@exact/reading", "a/b/c", "p/水", "🦀"];
    for name in names {
        println!(
            "DESIGN {}",
            serde_json::json!(["ns", name, namespace(name)])
        );
    }
    for name in
        BASE.iter()
            .copied()
            .chain(["radius.xs", "space", "radius", "space.XS", "ink", "label"])
    {
        println!(
            "DESIGN {}",
            serde_json::json!(["base", name, BASE.contains(&name)])
        );
    }
    for line in [
        0,
        LINE - 1,
        LINE,
        LINE + 5,
        LINE + 1048576,
        LINE + 2097152,
        crate::params::LINE - 1,
        crate::params::LINE,
        u32::MAX,
    ] {
        let at = span(&[7, 9], line, 42).map(|s| [s.source_id, s.line, s.col, s.end_col]);
        println!("DESIGN {}", serde_json::json!(["span", line, at]));
    }
    for (package, body) in [
        (
            "@exact/pkg",
            "forma pkg\n\ntheme\n  pkg.ink = #123456\n  pkg.paper = #ffffff\n",
        ),
        ("pkg", "forma bad\n\ntheme\n  bad.ink = #123456\n"),
        (
            "pkg",
            "forma pkg\n\ntheme\n  ink = #123456\n  pkg = #ffffff\n",
        ),
        (
            "pkg",
            "forma pkg\n\naxes\n  tone = day | night\n\ntheme\n  pkg.ink = #123456\n",
        ),
        ("space", "forma space\n\ntheme\n  space.md = 4px\n"),
        (
            "pkg",
            "forma pkg\n\ntheme\n  pkg.ink = #123456\n\nexports\n  pkg.ink\n",
        ),
        (
            "pkg",
            "forma pkg\n\ntheme\n  pkg.ink = #123456\n    when tone=night: #aaaaaa\n",
        ),
    ] {
        let isolated = forma::parse(body).unwrap();
        for override_app in [false, true] {
            let source = contract_syntax::DesignSource {
                path: "pkg.forma".into(),
                home: "pkg.forma".into(),
                text: body.into(),
                source_id: 7,
                bindable: false,
                package: Some(package.into()),
                root: None,
            };
            let own = if override_app {
                Some(forma::parse("forma app\n\ntheme\n  pkg.ink = #456789\n").unwrap())
            } else {
                None
            };
            let (merged, errors) = merge(own, &[source]);
            let mut names = Vec::new();
            for a in &isolated.axes {
                names.push((0, &a.name.value, a.name.line));
            }
            for a in isolated.exports.iter().flatten() {
                names.push((3, &a.value, a.line));
            }
            for t in &isolated.tokens {
                names.push((4, &t.name.value, t.name.line));
            }
            let diagnostics: Vec<_> = errors.iter().map(|e| (e.id, e.span.line)).collect();
            let selected: Vec<_> = merged
                .unwrap()
                .tokens
                .iter()
                .skip(usize::from(override_app))
                .map(|t| (t.name.value.clone(), t.name.line))
                .collect();
            println!(
                "DESIGN {}",
                serde_json::json!([
                    "merge",
                    package,
                    isolated.name,
                    body.lines().count(),
                    override_app,
                    names,
                    diagnostics,
                    selected
                ])
            );
        }
    }
}

#[test]
fn design_reference_vectors() {
    let body = "forma pkg\n\ntheme\n  pkg.ink = #111111\n  pkg.paper = #ffffff\n";
    let source = contract_syntax::DesignSource {
        path: "pkg.forma".into(),
        home: "pkg.forma".into(),
        text: body.into(),
        source_id: 7,
        bindable: false,
        package: Some("pkg".into()),
        root: None,
    };
    let list = [source];
    let merged = packages::merge(None, &list).0.unwrap();
    let mut f = forma::check_design(merged, vocab_ref()).unwrap();
    for context in [1, 2] {
        for name in [
            "pkg.paper",
            "other.ink",
            "label",
            "space.md",
            "pkg.not-standing",
        ] {
            let t = &mut f.tokens[0];
            t.names.clear();
            t.reads.clear();
            if context == 2 {
                t.reads.push(name.into());
            } else {
                t.names.push(name.into());
            }
            let wrong = packages::references(&f, &list, &[], &[]);
            assert!(wrong.len() <= 1);
            println!(
                "DESIGN {}",
                serde_json::json!([
                    "reference",
                    context,
                    name == "pkg.paper",
                    name == "label" || name == "space.md",
                    !wrong.is_empty()
                ])
            );
        }
    }
}

#[test]
fn design_package_messages() {
    use self::packages::merge;
    for (pkg, title, tag, word, body) in [
        ("@ex/p", "wrong", 6, "wrong", "theme\n  p.x = #111111"),
        (
            "p",
            "p",
            0,
            "tone",
            "axes\n  tone = hot | cold\n\ntheme\n  p.a = #222222",
        ),
        (
            "p",
            "p",
            1,
            "pad",
            "dials\n  pad: length = 8px  in 0px..32px\n\ntheme\n  p.a = #222222",
        ),
        (
            "p",
            "p",
            2,
            "Card.size",
            "theme\n  p.a = #222222\n\nparams\n  Card.size = 3px",
        ),
        (
            "p",
            "p",
            3,
            "p.a",
            "theme\n  p.a = #222222\n\nexports\n  p.a",
        ),
        ("@ex/p", "p", 4, "ink", "theme\n  ink = #222222"),
        ("p", "p", 4, "label", "theme\n  label = #222222"),
        ("p", "p", 4, "space.md", "theme\n  space.md = 5px"),
        (
            "p",
            "p",
            5,
            "icon.star",
            "theme\n  p.a = #222222\n\nicons\n  icon.star = icon(sf \"star\")",
        ),
    ] {
        let source = contract_syntax::DesignSource {
            path: "p.forma".into(),
            home: "p.forma".into(),
            text: format!("forma {title}\n\n{body}\n"),
            source_id: 31,
            bindable: false,
            package: Some(pkg.to_string()),
            root: None,
        };
        let parsed = forma::parse(&source.text).unwrap();
        assert_eq!(parsed.name, title);
        let (_, errors) = merge(None, &[source]);
        assert_eq!(errors.len(), 1, "{pkg} {body}");
        println!(
            "DESIGN {}",
            serde_json::json!(["pkgerr", tag, pkg, word, errors[0].id, errors[0].message])
        );
    }
}
