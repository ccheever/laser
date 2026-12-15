fn admission_cases(buf: &mut String) {
    let cx = crate::cx::LowerCx::default();
    let span = Span::point(1, 1);
    let at = Span::point(3, 2);
    let mut check = |prop: PropId, v: Expr, ty: Ty| {
        let name = "x";
        let (kind, s, bits) = match &v {
            Expr::Number(x, _) => (4, "", x.to_bits()),
            Expr::Str(s, _) => (1, s.as_str(), 0),
            _ => (6, "", 0),
        };
        let (code, msg) = match check_prop_value(&cx, name, &v, span, prop, &ty) {
            Ok(()) => (0, String::new()),
            Err(e) => {
                let tag = match e.id {
                    "lower-attr-value" if e.span == at => 5,
                    "lower-attr-value" => 1,
                    "lower-attr-type" => 2,
                    "lower-time-instant" => 3,
                    "lower-paragraph-dirs-literal" => 4,
                    _ => panic!("{}", e.id),
                };
                (tag, e.message)
            }
        };
        let ty_num = match ty {
            Ty::Unknown => 0,
            Ty::String => 1,
            Ty::Bool => 2,
            Ty::Number => 3,
            Ty::Option(_) => 4,
            _ => 5,
        };
        writeln!(
            buf,
            "admit\t{}\t{kind}\t{}\t{bits}\t{ty_num}\t{}\t{code}\t{}",
            prop as u32,
            hex(s),
            hex(ty.to_string()),
            hex(msg)
        )
        .unwrap();
    };
    for prop in PropId::ALL {
        if matches!(
            prop_syntax("x", prop),
            PropSyntax::ImageHint(_) | PropSyntax::Role | PropSyntax::Material | PropSyntax::Symbol
        ) {
            continue;
        }
        check(prop, Expr::Str("???".into(), at), Ty::String);
        if matches!(prop_syntax("x", prop), PropSyntax::Integer) {
            check(prop, Expr::Number(2.5, at), Ty::Number);
        }
        if matches!(
            prop_syntax("x", prop),
            PropSyntax::AriaWords(..) | PropSyntax::Words(..)
        ) {
            check(prop, Expr::Str("true".into(), at), Ty::Bool);
        }
    }
    for (p, words) in [
        (
            PropId::NavigationDetent,
            &[
                "",
                "  ",
                "50% medium",
                "fit-content",
                "fit-content large",
                "large 2",
                "100% large",
                "fit-content 2",
                "50 55%",
                "1 2 3 large",
                "1.5e2 200",
                "large bad",
                "0",
                "medium large",
                "2  3",
                "1\t2",
                "NaN",
            ][..],
        ),
        (
            PropId::Target,
            &["_bad", "_blank", "window-42", "window-", ""],
        ),
        (
            PropId::ParagraphDirs,
            &["ltr", "auto", "ltr rtl", "auto bad", "", "rtl\nauto", "LTR"],
        ),
        (
            PropId::SafeAreaExtend,
            &[
                "none",
                "top start",
                "start start",
                "",
                "end top bottom start",
                "\u{a0}none\u{a0}",
            ],
        ),
        (
            PropId::NavigationSplit,
            &[
                "none",
                "split",
                "placeholder",
                "0",
                "1.5",
                "NaN",
                "1e3",
                "-1",
                "inf",
            ],
        ),
    ] {
        for s in words {
            check(p, Expr::Str(s.to_string(), at), Ty::String);
        }
    }
    for p in [
        PropId::Datetime,
        PropId::Text,
        PropId::NavigationKey,
        PropId::Popover,
        PropId::AccessibilitySort,
        PropId::AccessibilityPressed,
    ] {
        for ty in [
            Ty::Bool,
            Ty::Number,
            Ty::String,
            Ty::Unknown,
            Ty::Option(Box::new(Ty::String)),
        ] {
            check(p, Expr::Ident("x".into(), at), ty);
        }
    }
    for s in exact_kernel_style::generated::MATERIALS
        .iter()
        .copied()
        .chain(["none", "bad", "Material", ""])
    {
        let msg = check_prop_value(
            &cx,
            "x",
            &Expr::Str(s.into(), at),
            span,
            PropId::BackgroundMaterial,
            &Ty::String,
        )
        .err()
        .map(|e| e.message)
        .unwrap_or_default();
        writeln!(buf, "material\t{}\t{}", hex(s), hex(msg)).unwrap();
    }
}
