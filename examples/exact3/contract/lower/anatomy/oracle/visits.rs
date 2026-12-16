fn visit_cases() {
    let span = Span::default();
    let var = |s: &str| Expr::Ident(s.into(), span);
    let lit = || Expr::Str("same".into(), span);
    let choose = |a, b| Expr::Ternary(Box::new(var("c")), Box::new(a), Box::new(b), span);
    let bind = |v, b| Expr::Let {
        name: "a".into(), value: Box::new(v), body: Box::new(b), span,
    };
    let opt = Expr::Match {
        subject: Box::new(var("v")), var: "a".into(),
        some: Box::new(var("a")), none: Box::new(lit()), span,
    };
    let mut many = var("a");
    for _ in 0..3 {
        many = bind(choose(var("a"), var("a")), many);
    }
    for e in [
        lit(), var("a"), choose(lit(),lit()), opt.clone(),
        bind(lit(), opt), bind(lit(), var("b")),
        bind(lit(), bind(var("a"), var("a"))),
        bind(choose(lit(), var("x")), choose(var("a"), var("a"))),
        bind(choose(lit(), lit()), many),
    ] {
        let input = AnatomyInput::new(&e, &[]);
        let mut leaves = Vec::new();
        reference_leaves(&e, &mut vec![], &mut leaves);
        let want: Vec<_> = leaves.into_iter().map(|leaf| {
            input.nodes.iter().position(|n| std::ptr::eq(*n, leaf)).unwrap()
        }).collect();
        println!("visits\t{:?}\t{:?}\t{want:?}", input.data, input.bindings);
    }
}
