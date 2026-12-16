#[test]
fn design_scan_vectors() {
    let mut examples = vec![
        "",
        "rgb(ink)",
        "RGB(ink)",
        "outer(rgb(ink),red)",
        "light-dark(#fff,rgb(ink))",
        "foo.bar.rgb(ink)",
        "rgb(red) rgb(ink)",
        "rgb(ink)rgb(ink)",
        "rgb(ink",
        "q(rgb(ink)",
        "rgb(ink))",
        "rgb(é.ink)",
        "🎨rgb(ink)",
        "rgb() ink",
        "ink(rgb(red))",
        "xxrgb(ink)",
        "rgb(ink2)",
        "rgb(.ink)",
        "color-mix(in srgb, ink 30%, white)",
        "none(ink) rgba(ink, .3)",
    ];
    let colours: Vec<_> = COLOUR_FNS
        .iter()
        .map(|name| format!("{name}(ink)"))
        .collect();
    examples.extend(colours.iter().map(String::as_str));
    for text in examples {
        let hits: Vec<_> = words(text)
            .filter(|w| *w == "ink")
            .map(|w| w.as_ptr() as usize - text.as_ptr() as usize)
            .collect();
        let result = std::panic::catch_unwind(|| expressions(text, &|w| w == "ink"));
        if text == "🎨rgb(ink)" {
            let panic = result.unwrap_err();
            let message = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap();
            assert!(message.contains("not a char boundary"), "{message}");
            println!("DESIGN {}", serde_json::json!(["expr", text, hits, null]));
            continue;
        }
        let ranges: Vec<_> = result
            .unwrap()
            .into_iter()
            .map(|w| [w.as_ptr() as usize - text.as_ptr() as usize, w.len()])
            .collect();
        println!("DESIGN {}", serde_json::json!(["expr", text, hits, ranges]));
    }
    let d = exact_forma::parse("forma t\n\ntheme\n  ink = #123456\n").unwrap();
    for mask in 0..16 {
        let literals: Vec<_> = ["rgb(ink)", "hsl(ink)", "rgb(ink)", "rgb(ink)"]
            .iter()
            .enumerate()
            .map(|(i, s)| {
                (
                    s.to_string(),
                    Span::point(i as u32, 1),
                    mask & (1 << i) != 0,
                )
            })
            .collect();
        let strict: Vec<_> = literals.iter().map(|t| t.2 as u8).collect();
        let read = Read {
            literals,
            computed: false,
            computed_measure: false,
            folded: Default::default(),
            rows: vec![],
            left: Default::default(),
        };
        let result: Vec<_> = read
            .bind(&d)
            .synthetic
            .iter()
            .map(|s| s.span.line)
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["selected", [0, 1, 0, 0], strict, result])
        );
    }
}

#[test]
fn design_literal_vectors() {
    let span = Span::point(7, 2);
    let word = |s: &str| Expr::Str(s.into(), span);
    let id = || Expr::Ident("a".into(), span);
    let num = || Expr::Number(1.0, span);
    let template = || Expr::Template(vec![TemplatePart::Text("part".into())], span);
    let pair = |x, y| Expr::Ternary(Box::new(id()), Box::new(x), Box::new(y), span);
    let bind = |x, y| Expr::Let {
        name: "a".into(),
        value: Box::new(x),
        body: Box::new(y),
        span,
    };
    for exp in [
        num(),
        word("a"),
        id(),
        template(),
        pair(word("yes"), word("no")),
        pair(num(), num()),
        pair(num(), word("a")),
        pair(template(), word("ok")),
        bind(word("hidden"), id()),
        bind(word("hidden"), num()),
        bind(num(), pair(word("x"), pair(template(), word("z")))),
    ] {
        let (nodes, items) = super::design_packet::leaf_rows(&exp);
        let mut leaves = vec![];
        literal_leaves(&exp, &mut leaves);
        let mut strict = vec![];
        values(&exp, &mut strict);
        let index = |s: &str| {
            items
                .iter()
                .position(|x| match x {
                    Expr::Str(v, _) => v == s,
                    Expr::Template(..) => s == "part",
                    _ => false,
                })
                .unwrap()
        };
        let actual: Vec<_> = leaves.iter().map(|x| index(&x.0)).collect();
        let all: Vec<_> = strict
            .iter()
            .map(|x| {
                assert!(x.2);
                index(&x.0)
            })
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["literals", nodes, literal(&exp), number(&exp), actual, all])
        );
    }
}

#[test]
fn design_role_rows() {
    let words=["label","-exact-label","Canvas","unknown","accent","é","label","LinkText",""];
    for mode in 0..3 {
        let rows=super::design_packet::role_rows(mode,&words);
        println!("DESIGN {}",serde_json::json!(["role_rows",mode,words,rows]));
    }
}
