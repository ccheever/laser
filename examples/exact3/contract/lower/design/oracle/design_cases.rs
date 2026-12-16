#[test]
fn design_private_vectors() {
    let fixture = include_str!("../tests/llp1245_regressions.rs");
    let mut texts: Vec<&str> = fixture
        .lines()
        .filter(|s| s.contains("ui.") || s.contains("var(--") || s.contains("space."))
        .map(str::trim)
        .collect();
    texts.extend([
        "",
        "abc",
        "x.y",
        "é.A",
        "_eu.glow",
        "z.-bad",
        "z.7",
        "a.b-9",
        "1.5px",
        "a..b",
        ".ui",
        "a.",
        "x_y.a.b",
        "π💧 A+B,c",
        "a b c",
        "a\nb",
        "-_.",
        "0#1",
        "aé.b",
        "東京.漢字",
    ]);
    for text in texts {
        let words: Vec<_> = scan::words(text)
            .map(|w| [(w.as_ptr() as usize) - (text.as_ptr() as usize), w.len()])
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["words", text, words, scan::dotted_name(text)])
        );
    }
    let axes: Vec<(String, Vec<String>)> = vec![
        ("size".into(), vec!["sm".into(), "lg".into()]),
        ("tone".into(), vec!["day".into(), "night".into()]),
    ];
    for n in 0..=2 {
        for text in [
            "",
            ", ",
            "size:sm",
            "size=x:y",
            "bad",
            "tone=night",
            "size=sm",
            "size=lg, tone=day",
            "tone=night,size=sm,tone=night",
            "size=lg size=x",
            "size=sm,size=lg",
            "size=sm, ,",
            "=x",
            "size=",
            "size=sm=lg",
            "size=sm\ttone=day",
            "夜=明",
            "size=💧",
        ] {
            let answer = check_pins(text, &axes[..n]).err();
            println!(
                "DESIGN {}",
                serde_json::json!(["pins", text, &axes[..n], answer])
            );
        }
    }
}

#[test]
fn design_leaf_vectors() {
    let s = Span::default();
    let id = |k: &str| Expr::Ident(k.into(), s);
    let lit = |k: &str| Expr::Str(k.into(), s);
    let pair = |a, b| Expr::Ternary(Box::new(id("test")), Box::new(a), Box::new(b), s);
    let bind = |k: &str, v, b| Expr::Let {
        name: k.into(),
        value: Box::new(v),
        body: Box::new(b),
        span: s,
    };
    for v in [
        id("x"),
        lit("a"),
        pair(lit("a"), lit("b")),
        bind("x", lit("a"), pair(id("x"), id("x"))),
        bind(
            "x",
            lit("a"),
            bind("y", id("x"), bind("x", lit("b"), pair(id("y"), id("x")))),
        ),
        bind("x", id("x"), id("x")),
        bind("z", lit("a"), id("b")),
        bind("x", pair(lit("a"), lit("b")), pair(id("x"), id("x"))),
    ] {
        let (data, items) = design_packet::leaf_rows(&v);
        let mut result = vec![];
        leaves(&v, &mut vec![], &mut result);
        let chosen: Vec<_> = result
            .iter()
            .map(|e| items.iter().position(|p| std::ptr::eq(*p, *e)).unwrap())
            .collect();
        println!("DESIGN {}", serde_json::json!(["leaves", data, chosen]));
    }
}

#[test]
fn design_measures() {
    use forma::Kind::*;
    let mut cx = LowerCx::default();
    for kind in [
        Color, Length, BoxShadow, TextShadow, Duration, Easing, Type, Family, Number,
    ] {
        println!(
            "DESIGN {}",
            serde_json::json!(["kind", kind as u32, kind_code(kind)])
        );
        cx.measures
            .push((kind.name().into(), kind, vec![kind.name().into()]));
        let kinds: Vec<_> = cx.measures.iter().map(|(_, k, _)| *k as u8).collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["number", kinds, number_tokens(&cx)])
        );
    }
    let keys: Vec<_> = cx.measures.iter().map(|(k, ..)| k).collect();
    for text in [
        "",
        "x",
        "length",
        " \nlength\t",
        "\u{3000}box-shadow\u{a0}",
        " number",
        "Number",
        "color",
    ] {
        let index = measure_written(&cx, text)
            .map(|(kind, _)| keys.iter().position(|&s| s == kind.name()).unwrap());
        println!(
            "DESIGN {}",
            serde_json::json!(["measure", keys, text, index])
        );
    }
    for value in [
        "#111111",
        "color(--p 1 0 0)",
        "CoLoR(--x)",
        "mix(color(--ink))",
        "color(-",
        "color(--",
        "color(1)",
    ] {
        let mut d = forma::parse("forma t\n\ntheme\n  ink = #111111\n").unwrap();
        d.tokens[0].value.value = value.into();
        stand_in_profiles(&mut d);
        println!(
            "DESIGN {}",
            serde_json::json!(["profile", [value], d.tokens[0].value.value == "transparent"])
        );
    }
}

#[test]
fn design_role_vectors() {
    let mut cases = std::collections::BTreeSet::new();
    for r in exact_kernel_style::COLOR_ROLES {
        cases.insert(r.name.to_string());
        cases.insert(r.alias.to_string());
        cases.insert(format!("-exact-{}", r.name.to_ascii_uppercase()));
        cases.insert(format!("var(--exact-{}, red)", r.name));
    }
    for s in [
        " x",
        " label",
        "label ",
        " LABEL ",
        " Canvas ",
        "label\u{2002}",
        "東京",
        "var(--exact-label",
        "var(--exact-accent, LinkText)",
        "var(--exact-accent, Canvas)",
        "VaR( --EXACT-Accent-Text,\u{a0} AccentColorText )",
        "var(--exact-accent, -exact-link)",
        "var(--exact-accent, -exact-label)",
        "-exact-",
        "VAR(--exact-linktext)",
        "i.n.k",
        "-other",
        "",
    ] {
        cases.insert(s.to_owned());
    }
    for s in cases {
        println!("DESIGN {}", serde_json::json!(["role", s, role_named(&s)]));
    }
}

#[test]
fn design_mode_vectors() {
    let mut cx = LowerCx::default();
    let span = Span::point(14, 12);
    let text = |s: &str| Expr::Str(s.into(), span);
    let computed = || Expr::Ident("computed".into(), span);
    for n in 0..=2 {
        cx.axes = vec![
            ("size".into(), vec!["s".into(), "m".into()]),
            ("tone".into(), vec!["day".into(), "night".into()]),
        ];
        cx.axes.truncate(n);
        for args in [
            vec![],
            vec![text("s")],
            vec![computed(), text("x")],
            vec![text("size"), computed()],
            vec![text("tone"), text("night")],
            vec![text("tone"), text("dawn")],
            vec![text("size"), text("m")],
            vec![text(""), text("")],
            vec![text("size"), text("x"), computed()],
        ] {
            let literals: Vec<_> = args
                .iter()
                .map(|a| match a {
                    Expr::Str(s, _) => Some(s),
                    _ => None,
                })
                .collect();
            let answer = set_mode_args(&cx, &args, span).err().map(|e| {
                assert_eq!(e.id, "forma-mode");
                assert_eq!(e.span, span);
                e.message
            });
            println!(
                "DESIGN {}",
                serde_json::json!(["mode", literals, cx.axes, answer])
            );
        }
    }
}

#[test]
fn design_plan_retains_length() {
    let mut file = contract_syntax::parse(
        "component App\n  view\n    text \"card\" padding=\"space.row\"\n"
    ).unwrap();
    file.design = Some(contract_syntax::DesignSource {
        path: "app.forma".into(),
        home: "app.forma".into(),
        text: "forma t\n\ntheme\n  space.row = 12px\n".into(),
        source_id: 1,
        bindable: false,
        package: None,
        root: None,
    });
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let (plan, _) = crate::lower_all(
        &checked, &analysis, None, false, crate::Profile::Web, None,
    ).unwrap();
    assert!(plan.theme.iter().any(|t| t.kind == 1));
}
