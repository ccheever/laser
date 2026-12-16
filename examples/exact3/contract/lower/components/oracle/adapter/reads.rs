fn stmts_pure_local(stmts: &[Stmt]) -> bool {
    let mut tags = Vec::new();
    statements(stmts, &mut tags, &mut |_| {});
    cl_ffi::ffi::cl_components_pure(&tags).unwrap()
}
fn statements<'a>(body: &'a [Stmt], tags: &mut Vec<u32>, f: &mut impl FnMut(&'a Expr)) {
    for stmt in body {
        match stmt {
            Stmt::Assign { expr, .. } => {
                tags.push(0);
                f(expr);
            }
            Stmt::Let { expr, .. } => {
                tags.push(1);
                f(expr);
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                tags.push(2);
                f(cond);
                statements(then, tags, f);
                statements(otherwise, tags, f);
            }
            Stmt::Match {
                subject,
                some,
                none,
                ..
            } => {
                tags.push(3);
                f(subject);
                statements(&some.1, tags, f);
                statements(none, tags, f);
            }
            Stmt::MatchArms { subject, arms, .. } => {
                tags.push(4);
                f(subject);
                for a in arms {
                    statements(&a.body, tags, f);
                }
            }
            _ => tags.push(5),
        }
    }
}
fn all_value_props_read(c: &Component, ct: &ComponentTypes) -> bool {
    reads(c, Some(ct), &mut BTreeSet::new())
}
pub(crate) fn extra_framed_reads<'a>(c: &'a Component, names: &mut BTreeSet<&'a str>) {
    assert!(reads(c, None, names));
}
fn reads<'a>(c: &'a Component, ct: Option<&ComponentTypes>, names: &mut BTreeSet<&'a str>) -> bool {
    let mut book = crate::components::Occurrences::default();
    let mut loans = vec![];
    let mut lend = |name: &'a str| {
        loans.push(name);
        book.add(name.as_bytes())
    };
    let mut events = Vec::new();
    let mut spans = crate::components::Occurrences::default();
    let mut emit = |origin: u32, e: &'a Expr| {
        for n in e.walk() {
            if let Expr::Ident(s, _) | Expr::Call(s, _, _) = n {
                events.extend([origin, lend(s)]);
                spans.span(n.span());
            }
        }
    };
    for s in &c.states {
        emit(0, &s.expr);
    }
    for a in &c.actions {
        statements(&a.body, &mut vec![], &mut |e| emit(1, e));
    }
    for d in &c.derives {
        emit(5, &d.expr);
    }
    for n in crate::components::view_projection(c, false).0 {
        match n {
            Node::Element {
                attrs, positional, ..
            } => {
                for a in attrs {
                    for e in contract_syntax::inline::attribute_values(a) {
                        emit(2, e);
                    }
                    if contract_analyze::is_handler(&a.name, &a.value) {
                        emit(3, &a.value);
                    }
                }
                for e in positional {
                    emit(6, e);
                }
            }
            Node::Use { args, .. } => {
                for a in args {
                    emit(4, &a.value);
                }
            }
            Node::WithStyle { attrs, .. } => {
                for e in attrs
                    .iter()
                    .flat_map(contract_syntax::inline::attribute_values)
                {
                    emit(2, e);
                }
            }
            _ => {}
        }
        if !matches!(n, Node::Element { .. }) {
            for e in n.exprs() {
                emit(6, e);
            }
        }
    }
    let mut props = Vec::new();
    if let Some(ct) = ct {
        for (p, [_, flags]) in c
            .props
            .iter()
            .zip(crate::components::checked_values(&ct.props).0)
        {
            props.push(if flags & 6 != 0 {
                u32::MAX
            } else {
                lend(&p.name)
            });
        }
    }
    let (keys, reps) = book.resolve(false);
    let mut visits = vec![0; events.len()];
    let used = cl_ffi::ffi::cl_components_frame_visits(
        0,
        &events,
        &keys,
        &spans.resolve(false).0,
        &mut vec![0; events.len() * 2],
        &mut visits,
    )
    .unwrap();
    assert_ne!(used, u32::MAX);
    let events = &visits[..used as usize * 2];
    for key in &mut props {
        if *key != u32::MAX {
            *key = keys[*key as usize];
        }
    }
    let mut mask = vec![0; reps.len()];
    let rc = cl_ffi::ffi::cl_components_reads(events, &props, ct.is_some(), &mut mask).unwrap();
    assert!(rc <= 1);
    names.extend(
        reps.into_iter()
            .zip(mask)
            .filter_map(|(i, m)| (m == 1).then_some(loans[i as usize])),
    );
    rc == 0
}
