fn reads(e: &Expr, bound: &mut Vec<String>, inside: bool, out: &mut Vec<String>) {
    let mut ids = Vec::<String>::new();
    let mut intern = |s: &str| -> u32 {
        let n = ids.iter().position(|t| t == s).unwrap_or_else(|| {
            ids.push(s.to_owned());
            ids.len() - 1
        });
        u32::try_from(n).unwrap()
    };
    let mut nodes = Vec::new();
    // Already emitted names are unavailable on every incoming edge.
    let mut bindings: Vec<_> = bound.iter().chain(out.iter()).map(|s| intern(s)).collect();
    let mut stack = vec![(e, u32::MAX, 0, u32::try_from(bindings.len()).unwrap())];
    while let Some((expr, parent, first, count)) = stack.pop() {
        let at = u32::try_from(nodes.len() / 5).unwrap();
        let (kind, name) = match expr {
            Expr::Ident(name, _) => (1, intern(name)),
            Expr::Ternary(..) | Expr::Match { .. } => (2, 0),
            _ => (0, 0),
        };
        nodes.extend([parent, kind, name, first, count]);
        let mut children: Vec<_> = expr.scoped_operands().into_iter().collect();
        while let Some((child, binds)) = children.pop() {
            let start = bindings.len();
            bindings.extend(binds.iter().map(|s| intern(&String::from(s))));
            stack.push((
                child,
                at,
                u32::try_from(start).unwrap(),
                u32::try_from(bindings.len() - start).unwrap(),
            ));
        }
    }
    let mut names = vec![0; ids.len()];
    let n = cl_ffi::cl_anatomy_reads(&nodes, &bindings, inside, &mut names).unwrap();
    out.extend(
        names[..n as usize]
            .iter()
            .map(|&id| ids[id as usize].clone()),
    );
}
