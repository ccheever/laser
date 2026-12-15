fn guard_cases(buf: &mut String) {
    let span = Span::point(3, 4);
    let cx = crate::cx::LowerCx::default();
    let mut probe = |name: &str, row: StyleId, value: Expr, ty: Ty| {
        let a = Attr {
            name: name.into(),
            value,
            span,
            written: true,
        };
        let r = check_style_value(
            &cx,
            &a,
            &[row],
            &ty,
            &[],
            &Scope::default(),
            &Shapes::default(),
        );
        let (code, msg) = match r {
            Ok(()) => (0, String::new()),
            Err(e) => {
                let c = match e.id {
                    "lower-attr-value" => 1,
                    "lower-attr-type" => 2,
                    "lower-css-position-area" => 3,
                    "lower-flex-basis" => 4,
                    "lower-css-user-select" => 5,
                    "lower-platform-color-literal" => 6,
                    "lower-font-face" => 7,
                    _ => panic!("{}", e.id),
                };
                (c, e.message)
            }
        };
        let (k, s, bits) = match &a.value {
            Expr::Number(n, _) => (4, "", n.to_bits()),
            Expr::Str(s, _) => (1, s.as_str(), 0),
            Expr::Bool(b, _) => (2 + *b as u32, "", 0),
            _ => unreachable!(),
        };
        let property;
        let expected = if row == StyleId::Transition {
            let Err(exact_motion::ParseError::UnknownProperty(p)) =
                exact_motion::Transitions::parse(s)
            else {
                panic!("expected an unknown transition property")
            };
            property = p;
            property.as_str()
        } else if let Err(StyleValueError::WrongKind { expected, .. }) =
            StyleProps::default().set_dynamic(row, &StyleValue::Text(s.into()))
        {
            expected
        } else {
            ""
        };
        writeln!(
            buf,
            "guard\t{}\t{}\t{k}\t{}\t{bits}\t{code}\t{}\t{}",
            hex(name),
            row as u32,
            hex(s),
            hex(expected),
            hex(msg)
        )
        .unwrap();
    };
    use StyleId::*;
    // A trailing space or tab must not hide the percentage suffix.
    for (name, row, values) in [
        ("text-indent", TextIndent, ["10% ", "10%", "10px "]),
        ("shape-margin", ShapeMargin, ["5% ", "5%", "5px "]),
        ("column-width", ColumnWidth, ["50%\t", "50%", "50px\t"]),
    ] {
        for v in values {
            probe(name, row, Expr::Str(v.into(), span), Ty::String);
        }
    }
    for (row, v) in [
        (PositionArea, "unknown"),
        (Transition, "not-a-real-property 1s"),
        (FlexBasis, "content"),
        (FlexBasis, "max-content"),
        (FlexBasis, " min-content "),
        (FlexBasis, "fit-content"),
        (TextIndent, "hanging"),
        (TextIndent, "12%"),
        (TextIndent, "each-line"),
        (TextWrapStyle, "pretty"),
        (TextWrapStyle, "stable"),
        (FontSmoothing, "none"),
        (FontSmoothing, "subpixel-antialiased"),
        (ColorScheme, "only"),
        (ColorScheme, "light dark"),
        (ShapeMargin, "30%"),
        (ColumnFill, "balance-all"),
        (ColumnWidth, "5%"),
        (BreakInside, "avoid-page"),
        (BreakBefore, "region"),
        (BreakAfter, "avoid-region"),
        (ColumnRuleStyle, "dashed"),
        (ColumnRuleStyle, "double"),
        (FontVariantNumeric, "normal ordinal"),
        (FontVariantNumeric, "slashed-zero"),
        (Width, "min-content"),
        (Height, "max-content"),
        (Width, "inherit"),
        (Width, "--exact-foo"),
        (Width, "var(--EXACT-test)"),
        (Width, "none"),
        (Width, "0%"),
        (Width, "auto"),
        (Width, "unset"),
        (Width, "10px"),
        (UserSelect, "contain"),
        (WrapFlow, "start"),
    ] {
        probe("x", row, Expr::Str(v.into(), span), Ty::String);
    }
    for word in [
        "bottom align bottom",
        "container top",
        "keyboard",
        "top top",
        "align",
        "bottom left align bottom",
        "auto",
        "",
        "foo",
    ] {
        probe(
            "-exact-safe-area-ignore",
            Width,
            Expr::Str(word.into(), span),
            Ty::String,
        );
    }
    for (row, x) in [
        (Widows, 1.),
        (Orphans, 1.),
        (Widows, 0.),
        (Orphans, -1.),
        (PressScale, -1.),
        (PressOpacity, 1.1),
        (BoxShadow, 10.),
        (Width, 2.),
        (Opacity, 0.5),
    ] {
        probe("x", row, Expr::Number(x, span), Ty::Number);
    }
    for b in [false, true] {
        probe("x", Width, Expr::Bool(b, span), Ty::Bool);
    }
}
