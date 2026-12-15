fn derive_rows<'a>(
    c: &'a Component,
    reads: &BTreeSet<&'a str>,
) -> (Vec<&'a str>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut names = Vec::new();
    let mut book = Occurrences::default();
    let mut lend = |s: &'a str| {
        names.push(s);
        book.add(s.as_bytes())
    };
    for s in reads {
        lend(s);
    }
    for p in &c.props {
        lend(&p.name);
    }
    let (mut defs, mut refs, mut binds) = (vec![], vec![], vec![]);
    for d in &c.derives {
        let name = lend(&d.name);
        let mut pending = vec![(&d.expr, Vec::<&str>::new())];
        while let Some((e, scope)) = pending.pop() {
            match e {
                Expr::Ident(s, _) => {
                    let start = binds.len() as u32;
                    for key in &scope {
                        binds.push(lend(key));
                    }
                    refs.extend([lend(s), start, binds.len() as u32]);
                }
                Expr::Call(s, _, _) => refs.extend([lend(s), u32::MAX, 0]),
                _ => {}
            }
            for (child, bound) in e.scoped_operands() {
                let mut inner = scope.clone();
                inner.extend(bound.iter());
                pending.push((child, inner));
            }
        }
        defs.extend([name, refs.len() as u32 / 3]);
    }
    let (ids, reps) = book.resolve(true);
    let mut flags = vec![0; reps.len()];
    for &i in &ids[..reads.len()] {
        flags[i as usize] |= 1;
    }
    for &i in &ids[reads.len()..reads.len() + c.props.len()] {
        flags[i as usize] |= 2;
    }
    for word in defs
        .iter_mut()
        .step_by(2)
        .chain(refs.iter_mut().step_by(3))
        .chain(&mut binds)
    {
        *word = ids[*word as usize];
    }
    (
        reps.into_iter().map(|i| names[i as usize]).collect(),
        flags,
        defs,
        refs,
        binds,
    )
}
