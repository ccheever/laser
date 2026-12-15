fn fields_cases(buf: &mut String) {
    let span = Span::point(2, 3);
    let lit = |s: &str| Expr::Str(s.into(), span);
    for key in [
        "paragraphDirs",
        "position-area",
        "position-try-fallbacks",
        "unrelated",
    ] {
        for tag in ["text", "textarea"] {
            for (name, word) in [
                ("markup", "markdown"),
                ("markup", "other"),
                ("popover", ""),
                ("a", "markdown"),
            ] {
                let attrs = [
                    Attr {
                        name: name.into(),
                        value: lit(word),
                        span,
                        written: true,
                    },
                    Attr {
                        name: key.into(),
                        value: lit("x"),
                        span: Span::point(3, 5),
                        written: true,
                    },
                ];
                let data = stream::Stream::new(&attrs, "");
                let raw: Vec<_> = data.rows.iter().flat_map(|v| v.to_le_bytes()).collect();
                for dirs in [false, true] {
                    let result = if dirs {
                        check_paragraph_dirs(tag, &attrs)
                    } else {
                        check_position_area(&attrs)
                    };
                    let (n, msg) = result
                        .err()
                        .map(|e| (e.span.line - 1, e.message))
                        .unwrap_or_default();
                    writeln!(
                        buf,
                        "field\t{dirs}\t{}\t{}\t{}\t{n}\t{}",
                        hex(tag),
                        hex(&data.text),
                        hex(&raw),
                        hex(msg)
                    )
                    .unwrap();
                }
            }
        }
    }
    for row in StyleId::ALL {
        writeln!(buf, "scheme\t{}\t{}", row as u32, scheme_colours(&[row])).unwrap();
    }
    for member in ["prefersColorScheme", "somethingElse"] {
        for (op, code) in [
            (contract_syntax::BinOp::Eq, 1),
            (contract_syntax::BinOp::Ne, 2),
        ] {
            for rhs in ["dark", "light", "other"] {
                let cond = Expr::Binary(
                    op,
                    Box::new(Expr::Member(
                        Box::new(Expr::Ident("a".into(), span)),
                        member.into(),
                        span,
                    )),
                    Box::new(lit(rhs)),
                    span,
                );
                for literal in [false, true] {
                    let yes = if literal {
                        lit("black")
                    } else {
                        Expr::None(span)
                    };
                    let e = Expr::Ternary(
                        Box::new(cond.clone()),
                        Box::new(yes),
                        Box::new(lit("white")),
                        span,
                    );
                    let a = Attr {
                        name: "c".into(),
                        value: e,
                        span,
                        written: true,
                    };
                    let msg = scheme_colour(&a, &[StyleId::TextColor])
                        .err()
                        .map(|e| e.message)
                        .unwrap_or_default();
                    writeln!(
                        buf,
                        "pair\t{}\t{code}\t{}\t{literal}\t{}",
                        hex(member),
                        hex(rhs),
                        hex(msg)
                    )
                    .unwrap();
                }
            }
        }
    }
    let mut cx = crate::cx::LowerCx::default();
    use exact_forma::Kind;
    cx.measures = vec![
        ("card-min".into(), Kind::Length, vec!["10px".into()]),
        ("count".into(), Kind::Number, vec!["2".into()]),
        ("rem".into(), Kind::Length, vec!["3px".into()]),
        (
            "multi".into(),
            Kind::Length,
            vec!["4px".into(), "8px".into()],
        ),
    ];
    for (s, words) in [
        ("1fr 9.5rem", &[][..]),
        ("card-min", &["card-min"]),
        ("minmax(card-min, 1fr)", &["minmax", "card-min"]),
        ("count rem multi", &["count", "rem", "multi"]),
        ("é · card-min/card-min", &["card-min", "card-min"]),
        ("card-min.abc 1rem", &["card-min.abc"]),
    ] {
        let attr = Attr {
            name: "grid-template-rows".into(),
            value: lit(s),
            span,
            written: true,
        };
        let result = grid_tokens(&cx, &attr);
        let changed = result.is_some();
        let Expr::Str(expected, _) = result.unwrap_or(attr).value else {
            unreachable!()
        };
        let mut replies = vec![];
        for w in words {
            let (kind, items) =
                crate::theme::measure_written(&cx, w).unwrap_or((Kind::Number, vec![]));
            let first = items.first().map_or("", String::as_str);
            replies.push((kind == Kind::Length) as u8);
            replies.extend(
                (u32::try_from(items.len()).expect("projection exceeds the K u32 limit"))
                    .to_le_bytes(),
            );
            replies.extend(
                (u32::try_from(first.len()).expect("projection exceeds the K u32 limit"))
                    .to_le_bytes(),
            );
            replies.extend(first.as_bytes());
        }
        writeln!(
            buf,
            "grid\t{}\t{}\t{changed}\t{}",
            hex(s),
            hex(replies),
            hex(expected)
        )
        .unwrap();
    }
}
