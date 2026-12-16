pub fn design_tokens(design: &contract_syntax::DesignSource) -> (Vec<ParamToken>, Vec<LowerError>) {
    let Ok(parsed) = exact_forma::parse(&design.text) else {
        return Default::default();
    };
    let mut tokens = vec![];
    let mut errors = vec![];
    let span = |at: &exact_forma::At<String>| {
        Span::at(
            at.line,
            at.col,
            at.col + at.value.len() as u32,
            design.source_id,
        )
    };
    for c in &parsed.components {
        let declared = cl_ffi::pairs(c.params.iter().map(|p| (p.name.value.as_str(), "")));
        for (index, p) in c.params.iter().enumerate() {
            let attrs = cl_ffi::pairs(
                p.range
                    .iter()
                    .chain(&p.meta)
                    .map(|(a, b)| (a.as_str(), b.as_str())),
            );
            let mut owner = vec![0; design.home.len() + 1 + c.name.value.len()];
            let max_refs = p.value.value.len() / 7;
            let mut hits = vec![0; 1 + 2 * max_refs];
            let mut rows = vec![0; 8 + 3 * (max_refs + 1 + p.meta.len())];
            // Reserve complete diagnostics for every unknown name and bad key.
            let mut bytes = vec![
                0;
                128 + 2 * owner.len()
                    + 2 * p.name.value.len()
                    + 3 * p.value.value.len()
                    + attrs.len()
                    + max_refs * (128 + owner.len() + declared.len())
                    + p.meta.len() * (160 + p.name.value.len())
            ];
            let n = cl_ffi::cl_params_metadata(
                design.home.as_bytes(),
                c.name.value.as_bytes(),
                &declared,
                p.name.value.as_bytes(),
                p.value.value.as_bytes(),
                &attrs,
                p.range.is_some(),
                index.try_into().unwrap(),
                design.package.as_ref().map_or(u32::MAX, |_| 0),
                design.root.as_ref().map_or(u32::MAX, |_| 0),
                &mut owner,
                &mut bytes,
                &mut hits,
                &mut rows,
            )
            .unwrap() as usize;
            assert!((8..=rows.len()).contains(&n));
            let source = &c.params[rows[5] as usize];
            let field =
                |a: u32, b: u32| String::from_utf8(bytes[a as usize..b as usize].to_vec()).unwrap();
            let mut start = rows[4];
            let mut attrs = vec![];
            for r in rows[8..n].chunks_exact(3) {
                match r[0] {
                    1 => attrs.push(ParamAttr {
                        name: field(start, r[1]),
                        value: ParamValue::Str(field(r[1], r[2])),
                        span: span(&source.name),
                    }),
                    2 => errors.push(LowerError {
                        id: "syntax-param-attribute",
                        message: field(start, r[2]),
                        span: span(&source.name),
                    }),
                    3 => errors.push(LowerError {
                        id: "forma-param-unknown",
                        message: field(start, r[2]),
                        span: span(&source.value),
                    }),
                    _ => unreachable!(),
                }
                start = r[2];
            }
            tokens.push(ParamToken {
                identity: cl_ffi::string(owner, rows[0]),
                token: field(rows[1], rows[2]),
                full: field(rows[2], rows[3]),
                param: ComponentParam {
                    name: source.name.value.clone(),
                    kind: source.kind.clone(),
                    default: field(rows[3], rows[4]),
                    default_span: span(&source.value),
                    span: span(&source.name),
                    attrs,
                },
                package: (rows[6] != u32::MAX).then(|| design.package.clone().unwrap()),
                root: (rows[7] != u32::MAX).then(|| design.root.clone().unwrap()),
            });
        }
    }
    (tokens, errors)
}
