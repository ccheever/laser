fn carried_visits(
    view: &[Node],
    own: &[Span],
    authored: Option<&contract_syntax::File>,
) -> Vec<u32> {
    let mut doc = live::View::new();
    let original = authored.map(|f| {
        doc.project(
            f.components
                .iter()
                .chain(&f.members)
                .map(|c| c.view.as_slice()),
            tags::style,
        )
    });
    let expanded = doc.project(std::iter::once(view), tags::style);
    // Slot zero is the single types table lent by the Checked owner.
    // Selective expansion carries no Checked claim.
    let checked = original.map(|source| [source, expanded, 0]);
    let mut hits = doc
        .scan(false, checked.as_ref().map_or(&[][..], |c| &c[..]))
        .into_iter()
        .peekable();
    let mut spans = vec![];
    let mut rows = vec![];
    for (i, r) in doc.rows.chunks_exact(3).enumerate() {
        let mut init = vec![];
        while hits.peek().is_some_and(|h| h.0 as usize == i) {
            let (_, span, mode) = hits.next().unwrap();
            if mode & 1 != 0 {
                spans.push(span)
            }
            if mode & 2 != 0 {
                init.push(span)
            }
        }
        let mid = own.len() + spans.len();
        spans.extend(init);
        rows.extend([
            r[2],
            mid.try_into().unwrap(),
            (own.len() + spans.len()).try_into().unwrap(),
        ]);
    }
    assert!(hits.next().is_none());
    carried_ids(own, &spans, &rows)
}
fn noted_names(noted: &mut Noted) -> &Tokens {
    match cache_step(&mut noted.job, 1, [false; 3], false) {
        1 => {
            let mut tokens = Tokens::of(
                noted.design.as_deref(),
                &noted.packages,
                noted.theme.as_ref(),
            );
            assert_eq!(cache_step(&mut noted.job, 2, [false; 3], tokens.parsed), 2);
            tokens.designed = noted.job[5] != 0;
            tokens.parsed = noted.job[6] != 0;
            noted.tables.push(tokens);
        }
        2 => {}
        _ => unreachable!(),
    }
    &noted.tables[noted.job[4] as usize]
}
