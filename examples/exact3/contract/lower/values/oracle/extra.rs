// Independent adapter witnesses. Keep these apart from the K batch count.
// Rust and the substituted crate record the same public results or errors.
fn binding_cases(path: &str) {
    let span = Span::point(1, 3);
    let cx = crate::cx::LowerCx::default();
    let mut report = String::new();
    let refusal = std::panic::catch_unwind(|| crate::metrics::grouped("not-in-schema"));
    match refusal {
        Ok(spelling) => writeln!(report, "metric value {spelling}").unwrap(),
        Err(e) => {
            let reason = e
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap();
            writeln!(report, "metric panic {reason}").unwrap();
        }
    }
    let text = |s: &str| Expr::Str(s.into(), span);
    for s in ["true", "false", "other"] {
        writeln!(report, "aria {s} {:?}", aria_bool_literal(&text(s))).unwrap();
    }
    for p in [
        PropId::AccessibilityPressed,
        PropId::AccessibilitySort,
        PropId::Spellcheck,
        PropId::Autocorrect,
    ] {
        writeln!(
            report,
            "words {p:?} {:?} {:?}",
            aria_words(p),
            bool_words(p)
        )
        .unwrap();
    }
    writeln!(
        report,
        "bool {}",
        aria_takes_bool(&["true", "false", "mixed"])
    )
    .unwrap();
    writeln!(
        report,
        "syntax {:?}",
        style_syntax(&tags::AttrTarget::Flex) as u32
    )
    .unwrap();
    let t = Expr::Template(
        vec![
            TemplatePart::Text("a".into()),
            TemplatePart::Expr(text("b")),
        ],
        span,
    );
    writeln!(report, "template {:?}", constant_text(&t)).unwrap();
    let fonts = [FontUse {
        font: crate::DeclaredFont {
            stack: exact_plan::StacksId(0),
            faces: vec![(400, false)],
        },
        italic: Some(false),
    }];
    use StyleId::*;
    for (row, value, ty) in [
        (Opacity, Expr::Ident("name".into(), span), Ty::String),
        (
            Opacity,
            Expr::Template(
                vec![TemplatePart::Text("prefix -exact-platform-color(".into())],
                span,
            ),
            Ty::String,
        ),
        (TextColor, text("rgb(foo)"), Ty::String),
        (BoxShadow, text("1px"), Ty::String),
        (FontStyle, text("italic"), Ty::String),
        (FontWeight, Expr::Number(700., span), Ty::Number),
        (Transition, text("width 1s"), Ty::String),
        (Transition, text("wobble 2s"), Ty::String),
        (Transition, text("left 100ms"), Ty::String),
    ] {
        let a = Attr {
            name: "x".into(),
            value,
            span,
            written: true,
        };
        let result = check_style_value(
            &cx,
            &a,
            &[row],
            &ty,
            &fonts,
            &Scope::default(),
            &Shapes::default(),
        );
        writeln!(report, "style {row:?} {result:?}").unwrap();
    }
    for gap in [
        "row-gap=`clamp(${8}px, 8vh, 20px)`",
        "column-gap=points(amount)",
    ] {
        let source = format!(
            "fn points(n: number) -> string = `${{n}}px`\ncomponent App:\n  state amount = 8\n  view:\n    column {gap}:\n      text \"ok\"\n"
        );
        let file = contract_syntax::parse(&source).unwrap();
        let checked = contract_types::check(&file, crate::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let result = crate::lower(&checked, &analysis, None).map(drop);
        writeln!(report, "gap {gap} {result:?}").unwrap();
    }
    std::fs::write(format!("{path}.bindings"), report).unwrap();
}
