fn box_cases(buf: &mut String) {
    let span = Span::point(1, 3);
    let lit = |s: &str| Expr::Str(s.into(), span);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let mut take = |tag: &str, inside: bool, attrs: Vec<Attr>| {
        let mut expected = Vec::new();
        let code = match crate::box_transform::lower(tag, inside, &attrs) {
            Ok(None) => 0,
            Err(e) => {
                assert_eq!(e.id, "lower-attr-tag");
                expected = e.message.into_bytes();
                2
            }
            Ok(Some(rows)) => {
                for a in rows {
                    expected.push(
                        ["translate", "rotate", "scale"]
                            .iter()
                            .position(|x| *x == a.name)
                            .unwrap() as u8,
                    );
                    let mut stack = vec![a.value];
                    while let Some(e) = stack.pop() {
                        match e {
                            Expr::None(_) => expected.push(0),
                            Expr::Str(s, _) => {
                                expected.push(1);
                                expected.extend(
                                    (u32::try_from(s.len())
                                        .expect("projection exceeds the K u32 limit"))
                                    .to_le_bytes(),
                                );
                                expected.extend(s.as_bytes());
                            }
                            Expr::Number(x, _) => {
                                expected.push(2);
                                expected.extend(x.to_bits().to_le_bytes());
                            }
                            Expr::Ternary(_, a, b, _)
                            | Expr::Match {
                                some: a, none: b, ..
                            } => {
                                expected.push(3);
                                stack.extend([*b, *a]);
                            }
                            Expr::Let { body, .. } => {
                                expected.push(4);
                                stack.push(*body);
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                1
            }
        };
        let s = stream::Stream::new(&attrs, "");
        let mask: Vec<_> = attrs
            .iter()
            .map(|a| crate::native::leftover(tag, a) as u8)
            .collect();
        let raw: Vec<_> = s.rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        writeln!(
            buf,
            "box\t{}\t{inside}\t{}\t{}\t{}\t{}\t{code}\t{}",
            hex(tag),
            crate::svg::is_element(tag),
            hex(s.text),
            hex(raw),
            hex(mask),
            hex(expected)
        )
        .unwrap();
    };
    for value in [
        "",
        "none",
        " NONE ",
        "scale(2)",
        "scale(0, -0)",
        "scale(0.01,1%)",
        "scale(1,2)",
        "scale(100%)",
        "scale(1e999)",
        "scale(NaN)",
        "scale(2,x)",
        "scale(1,2,3)",
        "scale()",
        "rotate(45deg)",
        "rotatez(3)",
        "RotateZ(,3,)",
        "rotate(1,2)",
        "rotate()",
        "translate(2px,3px)",
        "TranslateX(3px)",
        "translateY(50%)",
        "translateX(2,3)",
        "translate()",
        "translate(1,2,3)",
        "translate(1px)rotate(2deg) scale(.1)",
        "rotate(2)rotate(1)",
        "scale(2) translate(4)",
        "rotate(1) translateY(2)",
        "skewX()",
        "matrix3d()",
        "perspective()",
        "scaleZ()",
        "bad()",
        "t(",
        "scale(1) ?",
        "\u{a0}translate (   x   , y)\u{2003}rotate(z)",
        "translate(calc(1px + 2px))",
    ] {
        take("view", false, vec![attr("transform", lit(value))]);
    }
    for (tag, inside) in [
        ("text", true),
        ("text", false),
        ("svg", false),
        ("path", true),
        ("view", false),
    ] {
        take(tag, inside, vec![attr("transform", lit("oops"))]);
    }
    take("view", false, vec![]);
    take(
        "view",
        false,
        vec![attr("transform", Expr::Ident("x".into(), span))],
    );
    for name in ["rotate", "scale", "translate"] {
        take(
            "view",
            false,
            vec![attr(name, lit("x")), attr("transform", lit("scale(1)"))],
        );
    }
    let t = Expr::Ternary(
        Box::new(Expr::Bool(true, span)),
        Box::new(lit("translate(1px) rotate(4) scale(2)")),
        Box::new(lit("rotate(4) scale(200%)")),
        span,
    );
    let m = Expr::Match {
        subject: Box::new(Expr::None(span)),
        var: "x".into(),
        some: Box::new(t.clone()),
        none: Box::new(Expr::None(span)),
        span,
    };
    let l = Expr::Let {
        name: "y".into(),
        value: Box::new(lit("bad")),
        body: Box::new(m.clone()),
        span,
    };
    for e in [t, m, l, Expr::None(span)] {
        take("view", false, vec![attr("transform", e)]);
    }
}
