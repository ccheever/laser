fn derive_rows<'a>(
    c: &'a Component,
    reads: &BTreeSet<&'a str>,
) -> (Vec<&'a str>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
    fn walk<'a>(
        e: &'a Expr,
        path: &mut Vec<&'a str>,
        rows: &mut Vec<(&'a str, Option<Vec<&'a str>>)>,
        keys: &mut BTreeSet<&'a str>,
    ) {
        match e {
            Expr::Ident(n, _) => {
                keys.insert(n);
                rows.push((n, Some(path.clone())));
            }
            Expr::Call(n, _, _) => {
                keys.insert(n);
                rows.push((n, None));
            }
            _ => {}
        }
        for (child, scope) in e.scoped_operands() {
            let start = path.len();
            keys.extend(scope.iter());
            path.extend(scope.iter());
            walk(child, path, rows, keys);
            path.truncate(start);
        }
    }
    let mut keys = reads.clone();
    let mut exprs = Vec::new();
    for p in &c.props {
        keys.insert(&p.name);
    }
    for d in &c.derives {
        keys.insert(&d.name);
        let mut rows = Vec::new();
        walk(&d.expr, &mut Vec::new(), &mut rows, &mut keys);
        rows.sort_by_key(|row| row.0);
        exprs.push(rows);
    }
    let names: Vec<_> = keys.into_iter().collect();
    let id = |n: &str| names.binary_search(&n).unwrap() as u32;
    let mut flags: Vec<_> = names.iter().map(|n| u32::from(reads.contains(n))).collect();
    for p in &c.props {
        flags[id(&p.name) as usize] |= 2;
    }
    let (mut defs, mut refs, mut binds) = (Vec::new(), Vec::new(), Vec::new());
    for (d, rows) in c.derives.iter().zip(exprs) {
        for (n, path) in rows {
            let start = if path.is_some() {
                binds.len() as u32
            } else {
                u32::MAX
            };
            if let Some(v) = path {
                binds.extend(v.into_iter().map(id));
            }
            refs.extend([id(n), start, binds.len() as u32]);
        }
        defs.extend([id(&d.name), refs.len() as u32 / 3]);
    }
    (names, flags, defs, refs, binds)
}
