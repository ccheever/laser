fn position_cases(buf: &mut String) {
    let span = Span::point(1, 1);
    let lit = |v: &str| Expr::Str(v.into(), span);
    for name in [
        "transform",
        "perspective",
        "perspective-origin",
        "scale",
        "backgroundMaterial",
        "navigationKey",
        "contextTarget",
        "position",
        "overflow",
        "filter",
        "translate",
        "-exact-press-scale",
        "opacity",
        "other",
    ] {
        for v in ["none", "visible", "x", "hidden"] {
            writeln!(
                buf,
                "abs\t{}\t{}\t{}",
                hex(name),
                hex(v),
                crate::contain::contains_absolute(name, &lit(v))
            )
            .unwrap();
        }
    }
    for key in ["view", "scroll", "canvas", "text", "path"] {
        let Some(tag) = tags::tag(key) else {
            continue;
        };
        let fixed: Vec<_> = tag.fixed_styles.iter().map(|(id, _)| *id as u8).collect();
        let attr = |name: &str, value| Attr {
            name: name.into(),
            value,
            span,
            written: true,
        };
        for bits in 0..8 {
            let (svg, host, empty) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            let mut positions = vec![
                "-", "static", "relative", "unknown", "unset", "", "choice", "match", "dynamic",
                "sticky",
            ];
            if key == "view" && bits == 4 {
                positions.extend([
                    "markup",
                    "inset-",
                    "top",
                    "overflow-visible",
                    "-exact-grouped-separator-gap",
                    "-exact-grouped-edge-width",
                ]);
            }
            for p in positions {
                let mut attrs = vec![attr("overflow", lit("hidden"))];
                let expr = match p {
                    "choice" => Expr::Ternary(
                        Box::new(lit("x")),
                        Box::new(lit("relative")),
                        Box::new(lit("absolute")),
                        span,
                    ),
                    "match" => Expr::Match {
                        subject: Box::new(lit("x")),
                        var: "e".into(),
                        some: Box::new(lit("relative")),
                        none: Box::new(lit("sticky")),
                        span,
                    },
                    "dynamic" => Expr::Ident("p".into(), span),
                    _ => lit(p),
                };
                match p {
                    "markup" => attrs.push(attr("markup", lit("markdown"))),
                    "top" | "inset-" => attrs.push(attr(p, lit("0"))),
                    "overflow-visible" => attrs = vec![attr("overflow", lit("visible"))],
                    "-" => {}
                    _ => attrs.push(attr("position", expr)),
                }
                let data = stream::Stream::new(&attrs, "");
                let raw: Vec<_> = data.rows.iter().flat_map(|x| x.to_le_bytes()).collect();
                let (code, answer) =
                    match crate::contain::positioned(&tag, &attrs, svg, span, host, empty) {
                        Ok(None) => (0, String::new()),
                        Ok(Some(v)) => {
                            let a = v.last().unwrap();
                            let Expr::Str(t, _) = &a.value else {
                                unreachable!()
                            };
                            (u32::MAX, format!("{}\0{t}", a.name))
                        }
                        Err(e) => (2, format!("{}\0{}", e.id, e.message)),
                    };
                writeln!(
                    buf,
                    "position\t{}\t{}\t{}\t{}\t{bits}\t{code}\t{}",
                    tag.node_type as u32,
                    hex(&fixed),
                    hex(data.text),
                    hex(raw),
                    hex(answer)
                )
                .unwrap();
            }
        }
    }
}
