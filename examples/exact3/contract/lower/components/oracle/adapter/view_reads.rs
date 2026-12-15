fn expr_reads<'a>(value: &'a Expr, names: &mut BTreeSet<&'a str>, bound: &mut Vec<&'a str>) {
    let mut ids = BTreeMap::new();
    let mut intern = |s: &'a str| {
        let next = ids.len() as u32;
        *ids.entry(s).or_insert(next)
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
    let mut mask = vec![0; ids.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_view_reads(&refs, &scopes, &mut mask).unwrap(),
        0
    );
    names.extend(
        ids.into_iter()
            .filter(|(_, i)| mask[*i as usize] != 0)
            .map(|(s, _)| s),
    );
}
