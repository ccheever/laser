fn height_cases(buf: &mut String) {
    let span = Span::point(2, 3);
    let mut values: Vec<_> = [
        "none",
        "NONE",
        "unset",
        " UnSet ",
        "initial",
        "revert",
        "inherit",
        "revert-layer",
        "HIDDEN",
        "\tauto\r",
        "visible",
        "bad",
        "auto 0px",
        "auto -0px",
        "auto +4.2Px",
        "auto 1.2e2Px",
        "auto -2px",
        "auto 2rem",
        "auto calc(2px + 3px)",
        "0px",
        "-1px",
        "12px",
        "1em",
        "0",
        "auto none",
        "auto unset",
        "auto revert",
        "auto auto",
        "auto 3px 6px",
        "foo bar",
        "auto 1e99px",
        "auto 5.px",
        "auto .5px",
        "auto(2px)",
        "auto\u{a0}4px",
        "",
        " ",
        "auto 1e9999px",
        "auto 1e-99px",
    ]
    .iter()
    .map(|s| Expr::Str(s.to_string(), span))
    .collect();
    values.extend([
        Expr::None(span),
        Expr::Bool(true, span),
        Expr::Bool(false, span),
        Expr::Ident("dynamic".into(), span),
        Expr::Number(2.5, span),
        Expr::Number(-1.0, span),
    ]);
    for e in &values {
        let (k, raw, bits) = match e {
            Expr::Str(s, _) => (1, s.as_str(), 0),
            Expr::None(_) => (0, "", 0),
            Expr::Number(x, _) => (4, "", x.to_bits()),
            Expr::Bool(b, _) => (2 + *b as u32, "", 0),
            _ => (6, "", 0),
        };
        for visible in [false, true] {
            let result = if visible {
                crate::containment::check_content_visibility(e, "cv", span)
                    .map(|_| Expr::None(span))
            } else {
                crate::containment::contain_intrinsic_height_wire(e, "cv", span)
            };
            let (tag, msg) = match result {
                Ok(Expr::Str(s, _)) => (1, s),
                Ok(_) => (0, String::new()),
                Err(e) => {
                    assert_eq!(e.id, "lower-attr-value");
                    (2, e.message)
                }
            };
            let mut probes = [0u32; 2];
            if !visible && k == 1 {
                let text = raw.trim_matches([' ', '\t', '\n', '\r', '\x0c']);
                let px = text
                    .split_ascii_whitespace()
                    .last()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                for (i, id, t) in [
                    (0, StyleId::ContainIntrinsicHeight, px.as_str()),
                    (1, StyleId::ColumnWidth, text),
                ] {
                    exact_kernel_style::style::link_segments();
                    probes[i] = 1 + StyleProps::default()
                        .set_dynamic(id, &StyleValue::Text(t.into()))
                        .is_err() as u32;
                }
            }
            writeln!(
                buf,
                "height\t{visible}\t{k}\t{}\t{bits}\t{}\t{}\t{tag}\t{}",
                hex(raw),
                probes[0],
                probes[1] + 2,
                hex(msg)
            )
            .unwrap();
        }
    }
}
