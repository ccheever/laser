mod merge_wire {
    include!("merge_input.rs");
}

fn merge_sample(key: &str, left: Expr, right: Expr, written: bool) {
    let a = "A/ŷ";
    let b = "B`";
    let origin = Span::point(94, 2);
    let at = Span::point(120, 1);
    let id = |name: &str| Expr::Ident(name.into(), origin);
    let class = Attr {
        name: "class".into(),
        value: Expr::Ternary(
            Box::new(id("cond")),
            Box::new(id(a)),
            Box::new(id(b)),
            origin,
        ),
        span: origin,
        written: true,
    };
    let sa = [Attr {
        name: key.into(),
        value: left.clone(),
        span: at,
        written,
    }];
    let sb = [Attr {
        name: key.into(),
        value: right.clone(),
        span: Span::point(121, 1),
        written: true,
    }];
    let style = |name: &str| {
        if name == a {
            Some(sa.as_slice())
        } else {
            assert_eq!(name, b);
            Some(sb.as_slice())
        }
    };
    let mut input = vec![
        written as u8,
        crate::states::metric_in(&left) as u8,
        crate::states::metric_in(&right) as u8,
    ];
    for field in [
        a.as_bytes(),
        b.as_bytes(),
        &merge_wire::value(&left),
        &merge_wire::value(&right),
    ] {
        input.push(u8::try_from(field.len()).unwrap());
        input.extend(field);
    }
    let (code, data) = match rows_mapped(&[class], &style, &[], None, None) {
        Ok(Some((_, rows))) => {
            assert_eq!(rows.len(), 1);
            let row = &rows[0];
            assert_eq!(row.span, at);
            let action = match &row.value {
                Expr::Ternary(cond, l, r, span) => {
                    assert_eq!(*span, origin);
                    assert_eq!(**cond, id("cond"));
                    assert_eq!(l.span(), left.span());
                    assert_eq!(r.span(), right.span());
                    2
                }
                v => {
                    assert_eq!(v.span(), left.span());
                    assert_eq!(merge_wire::value(v), merge_wire::value(&left));
                    1
                }
            };
            (action + 4 * u64::from(row.written), vec![])
        }
        Ok(None) => unreachable!(),
        Err(e) => {
            assert_eq!(e.span, at);
            (8, format!("{}\0{}", e.id, e.message).into_bytes())
        }
    };
    emit("class_merge", key, &input, code, &data);
}

pub fn merges() {
    fn values(line: u32) -> Vec<Expr> {
        let span = Span::point(line, 1);
        let text = |s: &str| Expr::Str(s.into(), span);
        vec![
            Expr::None(span),
            text("a"),
            text("A"),
            text(""),
            text("-exact-list-row-inset"),
            Expr::Number(0., span),
            Expr::Number(-0., span),
            Expr::Number(f64::NAN, span),
            Expr::Number(14., span),
            Expr::Ident("A".into(), span),
            Expr::Let {
                name: "k".into(),
                value: Box::new(Expr::None(span)),
                body: Box::new(text("-exact-list-row-inset")),
                span,
            },
        ]
    }
    // Keep an unrecognized lookalike in the matrix below. Exercise
    // both actual metric inputs independently and under a let.
    for at in [Span::point(135, 1), Span::point(136, 1)] {
        let metric = Expr::Str("-exact-heading-title-weight".into(), at);
        let ordinary = Expr::Str("-exact-list-row-inset".into(), at);
        assert!(crate::states::metric_in(&metric));
        assert!(!crate::states::metric_in(&ordinary));
        let nested = Expr::Let {
            name: "k".into(),
            value: Box::new(Expr::None(at)),
            body: Box::new(metric.clone()),
            span: at,
        };
        for value in [metric, nested] {
            for written in [true, false] {
                merge_sample("width", value.clone(), ordinary.clone(), written);
                merge_sample("width", ordinary.clone(), value.clone(), written);
                merge_sample("width", value.clone(), value.clone(), written);
            }
        }
    }
    for key in [
        "width",
        "backgroundMaterial",
        "glassGroup",
        "buttonStyle",
        "listStyle",
        "testId",
        ":hover color",
    ] {
        for left in values(135) {
            for right in values(136) {
                for written in [true, false] {
                    merge_sample(key, left.clone(), right.clone(), written);
                }
            }
        }
    }
}
