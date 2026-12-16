fn scoped_subjects(l: &Lowerer<'_>) {
    use contract_syntax::ast::vnext::OutcomeSubject;
    use contract_types::{Ref, Scope};
    use match_view::MatchSubject;
    let mut scope = Scope::default();
    let span = Span::at(5, 2, 11, 3);
    scope.push(vec![
        ("p".into(), Ref::Prop(0), Ty::String),
        ("s".into(), Ref::Slot(0), Ty::Number),
        ("d".into(), Ref::Derive(0), Ty::Bool),
        ("r".into(), Ref::Resource(0), Ty::String),
        (
            "m".into(),
            Ref::Mutation(0),
            Ty::Option(Box::new(Ty::Number)),
        ),
        (
            "a".into(),
            Ref::Action(0),
            Ty::Action(Some(vec![Ty::Number])),
        ),
    ]);
    for level in 0..3 {
        if level == 1 {
            scope.push_each("r", Some("i"), Ty::Bool);
        }
        if level == 2 {
            scope.push_region(Some(("m".into(), Ref::Bound(0), Ty::String)));
        }
        for (i, n) in ["r", "m", "p", "s", "d", "a", "i", "x"].iter().enumerate() {
            let (kind, idx, tag) = match match_view::attribute_lookup(&scope, n) {
                None => (u32::MAX, u32::MAX, u32::MAX),
                Some((k, x, t)) => (
                    k,
                    x,
                    match t {
                        Ty::String => 4,
                        Ty::Bool => 5,
                        Ty::Number => 3,
                        Ty::Option(_) => 7,
                        Ty::Action(_) => 11,
                        _ => unreachable!(),
                    },
                ),
            };
            answer(
                "scope",
                format!(
                    "cl_attributes_scope_case(level:{level},query:{i},kind:{kind},idx:{idx},tag:{tag})"
                ),
            );
        }
        for (name, is_mutation) in [("r", false), ("m", true)] {
            let outcome = OutcomeSubject {
                name: name.into(),
                is_mutation,
                gate: None,
            };
            let expr = Expr::Ident(name.into(), span);
            match match_view::classify_subject(l, &expr, Some(&outcome), &scope, span) {
                Ok(MatchSubject::Resource {
                    index: 0,
                    ok_ty: Ty::String,
                    ..
                }) => assert!(level == 0 && !is_mutation),
                Ok(MatchSubject::Mutation {
                    index: 0,
                    ok_ty: Ty::Number,
                }) => assert!(level < 2 && is_mutation),
                Err(e) => assert!(e.id == "lower-match-subject" && level > u32::from(is_mutation)),
                _ => panic!("incorrect subject"),
            }
        }
        let missing = Expr::Ident("absent_name".into(), span);
        assert!(match_view::classify_subject(l, &missing, None, &scope, span).is_err());
    }
}
