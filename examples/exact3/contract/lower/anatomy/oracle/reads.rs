// Preserve scopes on operand edges so the K reader receives syntax,
// never a pre-computed set of free names.
fn read_cases() {
    fn id(s: &str) -> u32 {
        u32::from(s.as_bytes()[0] - b'a')
    }
    fn project_expr(
        e: &Expr,
        parent: u32,
        scope: &[String],
        nodes: &mut Vec<u32>,
        bindings: &mut Vec<u32>,
    ) {
        let i = (nodes.len() / 5) as u32;
        let (kind, name) = match e {
            Expr::Ident(n, _) => (1, id(n)),
            Expr::Ternary(..) | Expr::Match { .. } => (2, 0),
            _ => (0, 0),
        };
        nodes.extend([
            parent,
            kind,
            name,
            bindings.len() as u32,
            scope.len() as u32,
        ]);
        bindings.extend(scope.iter().map(|s| id(s)));
        for (child, binds) in e.scoped_operands() {
            let next: Vec<String> = binds.iter().map(String::from).collect();
            project_expr(child, i, &next, nodes, bindings);
        }
    }
    let span = Span::default();
    let var = |n: &str| Expr::Ident(n.into(), span);
    let choice = |condition: Expr, a: Expr, b: Expr| {
        Expr::Ternary(Box::new(condition), Box::new(a), Box::new(b), span)
    };
    let bind = |name: &str, value: Expr, body: Expr| Expr::Let {
        name: name.into(),
        value: Box::new(value),
        body: Box::new(body),
        span,
    };
    let branch = choice(var("a"), var("b"), var("c"));
    for expr in [
        var("a"),
        branch.clone(),
        choice(var("a"), var("a"), var("a")),
        bind("a", var("d"), branch.clone()),
        bind("b", branch.clone(), var("b")),
        choice(var("c"), bind("b", var("d"), branch.clone()), var("b")),
        choice(
            var("a"),
            branch.clone(),
            choice(var("d"), var("c"), var("e")),
        ),
    ] {
        for scope in [
            vec![],
            vec!["a".to_string()],
            vec!["a".to_string(), "c".to_string()],
        ] {
            let mut nodes = vec![];
            let mut bindings = vec![];
            project_expr(&expr, u32::MAX, &scope, &mut nodes, &mut bindings);
            for inside in [false, true] {
                let mut names = vec![];
                reads(&expr, &mut scope.clone(), inside, &mut names);
                let want: Vec<_> = names.iter().map(|n| id(n)).collect();
                println!("reads\t{nodes:?}\t{bindings:?}\t{inside}\t{want:?}");
            }
        }
    }
}
