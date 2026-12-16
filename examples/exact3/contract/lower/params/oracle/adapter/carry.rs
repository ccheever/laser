fn carried_visits(view: &[Node], own: &[Span]) -> Vec<u32> {
    let mut rows = Vec::new();
    let spans = std::cell::RefCell::new(Vec::new());
    // Collect all mentions, including those in let values that occur
    // outside the value-position traversal. K decides membership.
    let collect = |span| {
        spans.borrow_mut().push(span);
        false
    };
    for node in Node::walk(view) {
        let Node::Element { attrs, .. } = node else {
            continue;
        };
        for a in attrs {
            mentions(&a.value, &collect);
            let mid = own.len() + spans.borrow().len();
            for e in a.value.walk() {
                if let Expr::Let { value, .. } = e {
                    mentions(value, &collect);
                }
            }
            let end = own.len() + spans.borrow().len();
            rows.extend([
                tags::style(&a.name) as u32,
                mid.try_into().unwrap(),
                end.try_into().unwrap(),
            ]);
        }
    }
    carried_ids(own, &spans.into_inner(), &rows)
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
