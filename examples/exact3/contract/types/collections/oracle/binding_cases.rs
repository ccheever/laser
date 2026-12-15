use super::Collections;
use contract_syntax::{Component, File, Span};
fn probe(x: &Collections, c: &Component) {
    let loan = super::bind_input::Loan::new(c, x);
    let (code, message) = match x.check_bindings(c) {
        Ok(()) => (0, String::new()),
        Err(e) => {
            assert_eq!(e.id, "type-write-result-name");
            let ix = loan.sites.iter().position(|s| *s == e.span).unwrap();
            (ix as u32 + 1, e.message)
        }
    };
    crate::harvest::record(
        "binding",
        &loan.p,
        &loan.pool,
        "",
        "",
        "",
        code,
        message.as_bytes(),
    )
}
pub(crate) fn visit(f: &File) {
    for c in &f.components {
        let mut state = Collections::default();
        state.names = f.names.names.clone();
        for (&site, w) in f.names.collection_writes() {
            if let Some((name, _)) = &w.result {
                state
                    .results
                    .entry(c.span)
                    .or_default()
                    .insert(name.clone(), site);
                state.writes.insert(site, w.clone());
            }
        }
        probe(&state, c);
        if state.writes.is_empty() {
            continue;
        }
        let w = state.writes.values().next().unwrap().clone();
        let input = super::bind_input::Loan::new(c, &state);
        for b in input.p[1 + 7 * input.p[0] as usize..]
            .chunks_exact(11)
            .take(32)
        {
            let name = &input.pool[b[2] as usize..(b[2] + b[3]) as usize];
            let site = input.sites[b[5] as usize - 1];
            for source in [site.source_id, site.source_id.wrapping_add(1)] {
                let target = Span::at(3241, 5, 9, source);
                let mut record = w.clone();
                record.result = Some((name.into(), Span::at(3241, 15, 22, source)));
                if b[4] != 0 {
                    record.action = input.sites[b[4] as usize - 1]
                }
                let mut x = Collections::default();
                x.names = state.names.clone();
                x.results
                    .entry(c.span)
                    .or_default()
                    .insert(name.into(), target);
                x.writes.insert(target, record);
                probe(&x, c);
            }
        }
    }
}

pub(crate) fn additional() {
    use contract_syntax::{
        sequence::Sequence, Binding, Expr, PropertyDecl, PropertyForm, PropertyKind, PropertyLine,
        Task, TaskKind,
    };
    let src="type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id origin:\n  order (id)\ncomponent Notes\n  action save\n    write saved = notes.remove(\"k\")\n  view\n    text \"ok\"\n";
    let file = contract_syntax::parse(src).unwrap();
    for i in 0..16 {
        let mut f = file.clone();
        let at = Span::at(554 + i, 1, 5, 0);
        let e = Expr::Arrow {
            params: vec!["saved".into()],
            body: Box::new(Expr::Bool(false, at)),
            span: at,
        };
        let default = Expr::Number(1., at);
        let c = &mut f.components[0];
        match i {
            0..=3 => {
                let binding = Binding {
                    name: "x".into(),
                    expr: e,
                    span: at,
                };
                match i {
                    0 => c.states.push(binding),
                    1 => c.derives.push(binding),
                    2 => c.provides.push(binding),
                    _ => c.actions[0].body.push(contract_syntax::Stmt::Assign {
                        target: "y".into(),
                        expr: binding.expr,
                        span: at,
                    }),
                }
            }
            4..=7 => c.tasks.push(Task {
                name: "t".into(),
                span: at,
                kind: TaskKind::Every,
                gate: (i == 4).then(|| e.clone()),
                key: (i == 5).then(|| e.clone()),
                timer: (if i == 6 { e.clone() } else { default }, "ms".into(), at),
                options: if i == 7 {
                    vec![("x".into(), e, at)]
                } else {
                    vec![]
                },
            }),
            8..=11 => c.sequences.push(Sequence {
                name: "s".into(),
                span: at,
                ended: None,
                gate: (i == 8).then(|| e.clone()),
                key: (i == 9).then(|| e.clone()),
                tracks: if i == 10 { e.clone() } else { default },
                options: if i == 11 {
                    vec![("x".into(), e, at)]
                } else {
                    vec![]
                },
            }),
            _ => c.properties.push(PropertyDecl {
                name: "p".into(),
                kind: PropertyKind::Always,
                span: at,
                lines: vec![PropertyLine {
                    span: at,
                    form: PropertyForm::Expr(e),
                }],
            }),
        }
        visit(&f);
    }
}
