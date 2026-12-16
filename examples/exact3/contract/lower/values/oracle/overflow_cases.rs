fn overflow_cases(buf: &mut String) {
    let span = Span::point(1, 1);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let literal = |s: &str| Expr::Str(s.into(), span);
    let computed = || Expr::Ident("o".into(), span);
    let choice = |a, b| Expr::Ternary(Box::new(computed()), Box::new(a), Box::new(b), span);
    let mut check = |attrs: Vec<Attr>, y: &str| {
        let data = stream::Stream::new(&attrs, y);
        let raw: Vec<_> = data.rows.iter().flat_map(|x| x.to_le_bytes()).collect();
        let result = crate::overflow::Overflow::of(&attrs, y);
        let mut cases = Vec::new();
        for &(x, y) in &result.0 {
            for item in [x, y] {
                cases.extend(
                    item.map_or(u32::MAX, |s| {
                        u32::try_from(s.len()).expect("projection exceeds the K u32 limit")
                    })
                    .to_le_bytes(),
                );
                if let Some(word) = item {
                    cases.extend(word.as_bytes());
                }
            }
        }
        let flags = result.may_scroll() as u32
            | ((result.may_scroll_y() as u32) << 1)
            | match result.scrolls_y() {
                Some(false) => 4,
                Some(true) => 8,
                None => 12,
            };
        writeln!(
            buf,
            "overflow\t{}\t{}\t{}\t{flags}\t{}",
            hex(data.text),
            data.end,
            hex(raw),
            hex(cases)
        )
        .unwrap();
    };
    for y in ["visible", "scroll"] {
        check(vec![], y);
        for name in [
            "overflow",
            "overflow-x",
            "overflow-y",
            "overflowX",
            "overflowY",
            "other",
        ] {
            for s in [
                "clip",
                "clip visible",
                "visible clip",
                "clip auto",
                "visible",
                "hidden visible",
                "hidden",
                "auto",
                "scroll",
                "",
                "unset",
                "\u{2003}unset ",
                "  \t",
                "(a b) c d",
                "a) b (c",
                "hidden\u{a0}auto",
                "clip\x0cvisible",
                "auto\u{85}",
                "hidden\rauto",
                "Hidden AUTO",
                "visible visible visible",
                "\u{3000}",
                "unset auto",
                "))) hidden",
                "hidden\x0bauto",
                "é",
            ] {
                check(vec![attr(name, literal(s))], y);
            }
            check(vec![attr(name, computed())], y);
            check(vec![attr(name, Expr::None(span))], y);
        }
    }
    check(
        vec![
            attr("overflow-x", computed()),
            attr("overflow", literal("auto")),
        ],
        "visible",
    );
    check(
        vec![
            attr("overflow-x", literal("hidden")),
            attr("overflow-y", computed()),
        ],
        "visible",
    );
    for (a, b) in [
        ("hidden", "visible"),
        ("hidden visible", "hidden"),
        ("clip", "clip"),
        ("visible", "auto"),
    ] {
        check(
            vec![attr("overflow", choice(literal(a), literal(b)))],
            "visible",
        );
        check(
            vec![
                attr("overflowX", choice(literal(a), literal(b))),
                attr("overflowY", choice(literal("auto"), literal("clip"))),
            ],
            "visible",
        );
    }
    check(
        vec![attr("overflow", choice(literal("scroll"), computed()))],
        "visible",
    );
    check(
        vec![attr(
            "overflow",
            Expr::Let {
                name: "a".into(),
                value: Box::new(computed()),
                body: Box::new(Expr::Match {
                    subject: Box::new(computed()),
                    var: "a".into(),
                    some: Box::new(literal("clip hidden")),
                    none: Box::new(Expr::None(span)),
                    span,
                }),
                span,
            },
        )],
        "scroll",
    );
}
