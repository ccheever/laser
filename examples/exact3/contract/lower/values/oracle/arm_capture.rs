// Run the three original test bodies a second time under a local name
// binding that observes their arguments, without editing the test source.
mod harvest_arms {
    use super::*;
    include!("original_cases.rs");

    #[test]
    fn some_binding_is_not_a_let_initializer() {
        let span = Span::point(3, 7);
        let expr = Expr::Match {
            subject: Box::new(Expr::Some(Box::new(Expr::Str("x".into(), span)), span)),
            var: "x".into(),
            some: Box::new(Expr::Ident("x".into(), span)),
            none: Box::new(Expr::Number(0., span)),
            span,
        };
        let _ = computed_string_arm(
            &expr,
            &Scope::default(),
            &Shapes::default(),
            &[StyleId::Opacity],
            &[],
        );
    }
    #[test]
    fn typed_arm_and_match_shadow() {
        let span = Span::point(4, 5);
        let inner = Span::point(4, 8);
        let typed = Expr::Typed(
            Box::new(Expr::Str("text".into(), inner)),
            contract_syntax::TypeExpr::Named("string".into(), span),
            span,
        );
        let shadow = Expr::Let {
            name: "x".into(),
            value: Box::new(Expr::Str("outer".into(), inner)),
            body: Box::new(Expr::Match {
                subject: Box::new(Expr::Some(Box::new(Expr::Number(1., span)), span)),
                var: "x".into(),
                some: Box::new(Expr::Ident("x".into(), span)),
                none: Box::new(Expr::Number(2., span)),
                span,
            }),
            span,
        };
        for expr in [typed, shadow] {
            let _ = computed_string_arm(
                &expr,
                &Scope::default(),
                &Shapes::default(),
                &[StyleId::Opacity],
                &[],
            );
        }
    }
    fn computed_string_arm<'a>(
        e: &'a Expr,
        scope: &Scope,
        shapes: &Shapes,
        rows: &[StyleId],
        bound: &[Bound<'a>],
    ) -> Option<Span> {
        super::super::tests::observed_visits(Some(0));
        let expected = super::super::computed_string_arm(e, scope, shapes, rows, bound);
        let visits = super::super::tests::observed_visits(None).unwrap();
        let mut graph = super::arm_projection::Arms::default();
        graph.push(e, scope, shapes, rows);
        let bytes: Vec<_> = graph.rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        let spans: Vec<_> = graph
            .spans
            .iter()
            .flat_map(|s| [s.line, s.col, s.end_col, s.source_id])
            .flat_map(u32::to_le_bytes)
            .collect();
        let target: Vec<_> = expected
            .iter()
            .flat_map(|s| [s.line, s.col, s.end_col, s.source_id])
            .flat_map(u32::to_le_bytes)
            .collect();
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(std::env::var("CL_VALUES_VECTORS").unwrap())
            .unwrap();
        writeln!(
            f,
            "arms\t{}\t{}\t{}\t{visits}",
            hex(bytes),
            hex(spans),
            hex(target)
        )
        .unwrap();
        expected
    }
}
