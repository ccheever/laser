pub fn written_ranges(
    design: &exact_forma::Design,
    params: &[ParamToken],
    identities: &[String],
    vocab: &exact_forma::Vocab,
    file: Option<&str>,
) -> Vec<(u32, u32, LowerError)> {
    use cl_ffi::FormaInput as Input;
    let mut wire = Input::default();
    wire.row(1, 1, 1, &design.name, "", 0);
    for (tag, list) in [(4, &design.tokens), (6, &design.params)] {
        for t in list {
            wire.row(
                tag,
                t.value.line,
                t.name.col,
                &t.name.value,
                &t.value.value,
                t.value.col,
            );
            for w in &t.whens {
                wire.row(
                    11,
                    w.value.line,
                    w.value.col,
                    "",
                    &w.value.value,
                    w.value.col,
                );
            }
        }
    }
    let (bindings, mut slots) = Resolver::buffers(params, identities);
    let mut meta = Vec::with_capacity(5 * params.len());
    let mut fields = Vec::new();
    for (i, p) in params.iter().enumerate() {
        let id = u32::try_from(i).unwrap();
        let first = u32::try_from(fields.len()).unwrap();
        fields.extend(p.identity.as_bytes());
        let mid = u32::try_from(fields.len()).unwrap();
        let attrs: Vec<_> = p.param.attrs.iter().map(|a| a.value.text()).collect();
        fields.extend(cl_ffi::pairs(
            p.param
                .attrs
                .iter()
                .zip(&attrs)
                .map(|(a, v)| (a.name.as_str(), v.as_str())),
        ));
        meta.extend([
            first,
            mid,
            u32::try_from(fields.len()).unwrap(),
            p.package.as_ref().map_or(u32::MAX, |_| id),
            p.root.as_ref().map_or(u32::MAX, |_| id),
        ]);
    }
    let stem = probe_stem(
        design
            .tokens
            .iter()
            .chain(&design.icons)
            .chain(&design.params)
            .map(|t| t.name.value.as_str())
            .chain(design.dials.iter().map(|d| d.name.value.as_str()))
            .chain(design.axes.iter().map(|a| a.name.value.as_str())),
    );
    let n = wire.0.len();
    let mut data = vec![0; 2 * n + 8];
    let mut marks = vec![0; data.len()];
    let mut ids = vec![0; 5 * (n + 1)];
    let mut edges = vec![0; 2 * n];
    let mut words = vec![0; n];
    let mut triples = vec![0; 3 * (1 + n / 24)];
    let mut why = vec![0; 128 + 2 * bindings.len() + 2 * n + fields.len()];
    let mut chosen = vec![0; design.params.len()];
    let mut owners = vec![0; 4 * chosen.len()];
    let mut defaults = vec![0; params.len()];
    let mut state = [0; 6];
    let mut reply = 0;
    let mut findings = Vec::new();
    let mut errors = Vec::new();
    let mut layout = None;
    loop {
        let size = cl_ffi::cl_params_written(
            &wire.0,
            &bindings,
            &fields,
            file.unwrap_or_default().as_bytes(),
            file.is_some(),
            &meta,
            reply,
            state[0],
            &mut state,
            &mut defaults,
            &mut data,
            &mut marks,
            &mut why,
            &mut slots,
            &mut ids,
            &mut edges,
            &mut words,
            &mut triples,
            &mut chosen,
            &mut owners,
        )
        .unwrap() as usize;
        assert!(size <= chosen.len());
        if size == 0 {
            break;
        }
        let folds = layout.get_or_insert_with(|| exact_forma::params::Params {
            list: params
                .iter()
                .zip(&defaults)
                .map(|(p, &from)| exact_forma::params::Param {
                    token: p.token.clone(),
                    full: p.full.clone(),
                    kind: p.param.kind.clone(),
                    default: p.param.default.clone(),
                    from_design: from != 0,
                })
                .collect(),
            components: identities.to_vec(),
            joined: vec![],
            joined_icons: vec![],
        });
        let batch = &owners[..4 * size];
        let values: Vec<_> = batch
            .chunks_exact(4)
            .map(|r| {
                let offset = r[3] as usize;
                exact_forma::At {
                    line: r[2],
                    col: Input::word_at(&data, offset),
                    value: Input::field(&data, offset + 4),
                }
            })
            .collect();
        let at: Vec<_> = batch
            .chunks_exact(4)
            .zip(&values)
            .map(|(r, v)| (r[0] as usize, v))
            .collect();
        let mut probe = exact_forma::params::laid(&probe_tables(design, &at, &stem), folds);
        crate::theme::stand_in_profiles(&mut probe);
        let Ok(result) = exact_forma::check_design(probe, vocab) else {
            reply = 2;
            continue;
        };
        reply = 1;
        let folding = Folded::new(&result);
        for ((r, v), &handle) in batch.chunks_exact(4).zip(&values).zip(&chosen) {
            let span = Span::at(v.line, v.col, v.col, 0);
            for e in folded_in(
                std::slice::from_ref(&params[r[1] as usize]),
                &folding,
                &[],
                Some(span),
            ) {
                let kind = match e.id {
                    "forma-param-range" => 1,
                    "forma-range-unit" => 2,
                    _ => 0,
                };
                findings.extend([handle, v.line, v.col, kind]);
                errors.push(Some((v.line, v.col, e)));
            }
        }
    }
    let mut order = vec![0; errors.len()];
    let count = cl_ffi::cl_params_findings(&findings, &mut order).unwrap() as usize;
    assert!(count <= order.len());
    order[..count]
        .iter()
        .map(|&i| errors[i as usize].take().unwrap())
        .collect()
}
