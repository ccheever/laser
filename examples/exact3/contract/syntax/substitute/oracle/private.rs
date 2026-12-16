// Appended to inline.rs only in the separate private-interface executable.
pub(crate) fn probe() {
    use crate::Span;
    use subst::SubstitutionValue;
    let file = crate::parse(include_str!("actions.txt")).unwrap();
    let span = Span::point(7, 8);
    let ident = |s: &str| Expr::Ident(s.to_string(), span);
    let records = BTreeSet::new();
    for (target, authored, capture) in [
        ("store", 1, false),
        ("store", 0, false),
        ("store", 0, true),
        ("missing", 0, false),
        ("start", 0, false),
    ] {
        let mut actions = file.components[0].actions.clone();
        if capture {
            actions[2].params[0].name = "@capture:value".into();
        }
        actions[0].body = vec![Stmt::Call {
            action: format!("{}{target}", calls::MARK),
            args: if target == "start" {
                vec![]
            } else {
                vec![ident("held")]
            },
            body: vec![],
            authored,
            curried: 0,
            binding: Some(span),
            span,
        }];
        let mut args = BTreeMap::from([
            ("held".to_owned(), (ident("x"), Owner::Root)),
            ("unused".to_owned(), (ident("y"), Owner::Root)),
        ]);
        let mut errors = Vec::new();
        calls::resolve(&mut actions, &records, &file, &mut args, &mut errors);
        println!("{:?} {args:?} {errors:?}", actions[0]);
    }
    let values = BTreeMap::from([("r".to_owned(), ident("value"))]);
    let resources = BTreeMap::from([("r".to_owned(), "resource#2".to_owned())]);
    let empty = BTreeMap::new();
    let mut env = Subst::new(&values, &records)
        .with_resources(&resources)
        .with_resources(&empty);
    let subject = crate::OutcomeSubject {
        name: "r".into(),
        is_mutation: false,
        gate: Some(Box::new(ident("r"))),
    };
    println!("{:?}", subst::subst_outcome_subject(&subject, &mut env));
    let mut names = BTreeSet::new();
    "key".to_string().free_names(&mut names);
    Expr::Call("run".into(), vec![ident("r")], span).free_names(&mut names);
    println!("{names:?}");
}
