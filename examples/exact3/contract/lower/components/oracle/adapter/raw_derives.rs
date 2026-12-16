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
    let (mut defs, mut events, mut binds) = (vec![], vec![], vec![]);
    let mut end = 0;
    for d in &c.derives {
        let name = lend(&d.name);
        end += project_visit(&d.expr, &[], &mut lend, &mut events, &mut binds);
        defs.extend([name, end]);
    }
    let (ids, reps) = book.resolve(true);
    let mut flags = vec![0; reps.len()];
    for &i in &ids[..reads.len()] {
        flags[i as usize] |= 1;
    }
    for &i in &ids[reads.len()..reads.len() + c.props.len()] {
        flags[i as usize] |= 2;
    }
    for word in defs.iter_mut().step_by(2) {
        *word = ids[*word as usize];
    }
    let refs = resolve_visits(events, binds, &ids, true);
    assert_eq!(refs.len() / 3, end as usize);
    (
        reps.into_iter().map(|i| names[i as usize]).collect(),
        flags,
        defs,
        refs,
        Vec::new(),
    )
}
