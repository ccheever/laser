fn probe_stem<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let table = cl_ffi::pairs(names.map(|s| (s, "")));
    let mut used = vec![0; table.len() / 8 + 1];
    let mut dst = vec![0; 21];
    let n = cl_ffi::cl_params_stem(&table, &mut used, &mut dst).unwrap();
    cl_ffi::string(dst, n)
}
fn probe_plan(count: usize, changes: &[u32]) -> Vec<u32> {
    let mut plan = vec![0; count + 2];
    let id = cl_ffi::cl_params_probe(0, changes, &mut plan).unwrap();
    assert_eq!(id, 1);
    plan
}
fn probe_tables(
    design: &exact_forma::Design,
    at: &[(usize, &exact_forma::At<String>)],
    stem: &str,
) -> exact_forma::Design {
    let changes = at
        .iter()
        .map(|(i, _)| u32::try_from(*i).unwrap())
        .collect::<Vec<_>>();
    let plan = probe_plan(design.params.len(), &changes);
    assert_eq!(&plan[..2], &[1, 1]);
    use cl_ffi::FormaInput as Input;
    let mut input = Input::default();
    input.row(1, 1, 1, &design.name, "", 0);
    for t in &design.tokens {
        input.row(
            4,
            t.name.line,
            t.name.col,
            &t.name.value,
            &t.value.value,
            t.value.col,
        );
    }
    for d in &design.dials {
        input.row(
            3,
            d.name.line,
            d.name.col,
            &d.name.value,
            &d.value.value,
            d.value.col,
        );
    }
    for (t, &change) in design.params.iter().zip(&plan[2..]) {
        input.row(
            6,
            t.name.line,
            t.name.col,
            &t.name.value,
            &t.value.value,
            t.value.col,
        );
        if change != u32::MAX {
            let v = at[change as usize].1;
            input.row(11, v.line, v.col, "", &v.value, v.col);
        }
    }
    let mut data = vec![0; input.0.len() * 3 + 16];
    let mut rows = vec![0; data.len() * 3 + design.dials.len() * (stem.len() + 80)];
    let mut values = vec![0; design.params.len()];
    let mut chosen = values.clone();
    let mut dials = vec![0; design.dials.len()];
    let end = cl_ffi::cl_params_material(
        &input.0,
        stem.as_bytes(),
        &mut data,
        &mut rows,
        &mut chosen,
        &mut values,
        &mut dials,
    )
    .unwrap();
    assert_ne!(end, 0);
    let bytes = &rows[..end as usize];
    let mut probe = design.clone();
    let decode = |p: usize| {
        let v = p + 44 + Input::word_at(bytes, p + 36) as usize;
        exact_forma::At {
            value: Input::field(bytes, v + 4),
            line: Input::word_at(bytes, p + 16),
            col: Input::word_at(bytes, v),
        }
    };
    for (row, p) in probe.params.iter_mut().zip(values) {
        if p != 0 {
            row.value = decode(p as usize);
            row.whens.clear();
        }
    }
    for p in dials.into_iter().map(|p| p as usize) {
        let name = exact_forma::At {
            value: Input::field(bytes, p + 36),
            line: Input::word_at(bytes, p + 28),
            col: Input::word_at(bytes, p + 32),
        };
        probe.tokens.push(exact_forma::Token {
            name,
            kind: None,
            value: decode(p),
            whens: vec![],
            meta: vec![],
        });
    }
    probe
}
