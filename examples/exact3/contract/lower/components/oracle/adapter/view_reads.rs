fn expr_reads<'a>(value: &'a Expr, names: &mut BTreeSet<&'a str>, bound: &mut Vec<&'a str>) {
    let mut book = Occurrences::default();
    let mut loans = Vec::new();
    let mut intern = |s: &'a str| {
        loans.push(s);
        book.add(s.as_bytes())
    };
    let mut refs = Vec::new();
    let mut scopes = Vec::new();
    let mut stack = vec![(value, bound.clone())];
    while let Some((e, scope)) = stack.pop() {
        if let Expr::Ident(n, _) = e {
            let start = scopes.len() as u32;
            scopes.extend(scope.iter().map(|s| intern(s)));
            refs.extend([intern(n), start, scopes.len() as u32]);
        }
        for (child, binds) in e.scoped_operands() {
            let mut inner = scope.clone();
            inner.extend(binds.iter());
            stack.push((child, inner));
        }
    }
    let (ids, reps) = book.resolve(false);
    for key in refs.iter_mut().step_by(3).chain(&mut scopes) {
        *key = ids[*key as usize];
    }
    let mut mask = vec![0; reps.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_view_reads(&refs, &scopes, &mut mask).unwrap(),
        0
    );
    names.extend(
        reps.into_iter()
            .zip(mask)
            .filter(|(_, m)| *m != 0)
            .map(|(i, _)| loans[i as usize]),
    );
}
