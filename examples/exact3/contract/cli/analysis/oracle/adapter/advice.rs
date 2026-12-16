use cli_k::build_advice as k;
use contract_lower::Profile;

pub(crate) fn compile_in(
    cx: &mut crate::cx::CompileCx<'_>,
    path: &Path,
    mapped: bool,
    profile: Profile,
    publication: Option<Option<&str>>,
) -> Result<Advised, Vec<PreflightDiagnostic>> {
    let kind = u32::from(publication.is_some());
    let terminal = profile == Profile::Terminal;
    let mut refused = sources::Refused::default();
    let mut op = k::cli_advice_begin(kind).unwrap();
    let mut root = None;
    let mut source = None;
    let mut entry = None;
    let mut loaded = None;
    let mut errors = None;
    let mut admission = None;
    while (21..=25).contains(&op) {
        match op {
            21 => match app_root(path) {
                Ok(dir) => root = Some(dir),
                Err(e) => errors = Some(e),
            },
            22 => match crate::read_source_in(cx, path) {
                Ok(text) => source = Some(text),
                Err(e) => errors = Some(vec![e]),
            },
            23 => match sources::read_entry_source(cx, root.as_ref().unwrap(), path) {
                Ok(text) => entry = Some(text),
                Err(e) => errors = Some(vec![e]),
            },
            24 | 25 => {
                let dir = root.as_ref().unwrap();
                let result = if op == 24 {
                    Ok(sources::load_partial_in(
                        cx,
                        path,
                        source.as_ref().unwrap(),
                        dir,
                        &mut refused,
                    ))
                } else {
                    sources::load_admitted(
                        cx,
                        path,
                        entry.as_ref().unwrap(),
                        dir,
                        dir,
                        &dir.join("app.ts"),
                        &mut refused,
                        publication.unwrap(),
                        None,
                    )
                };
                match result {
                    Ok(Ok(program)) => loaded = Some(program),
                    Ok(Err(e)) => errors = Some(e),
                    Err(e) => admission = Some(e),
                }
            }
            _ => unreachable!(),
        }
        let collection = loaded
            .as_ref()
            .is_some_and(|(file, _)| !file.collections().is_empty());
        let code = if admission.is_some() {
            2
        } else {
            u32::from(errors.is_some())
        };
        op = k::cli_advice_resume(
            kind,
            op,
            code,
            collection,
            !refused.errors.is_empty(),
            terminal,
        )
        .unwrap();
    }
    if op == 2 {
        return Err(admission.unwrap());
    }
    if op == 1 {
        let e = refused.join::<()>(Err(errors.unwrap())).unwrap_err();
        return Ok(Advised {
            surfaces: Err(e.clone()),
            clocks: vec![],
            compiled: (Err(e), vec![]),
        });
    }
    let (file, sources) = loaded.unwrap();
    let root = root.unwrap();
    let collection = !file.collections().is_empty();
    let mut surfaces = None;
    let mut clocks = vec![];
    let mut warnings = vec![];
    while op != 31 {
        match op {
            28 => surfaces = Some(surface_advice(&root, &file, &sources)),
            29 => clocks = clock_advice(&file, &sources),
            30 => warnings.extend(
                crate::terminal::check(&file)
                    .err()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|e| CompileError {
                        pass: "warning",
                        ..sources.resolve(e)
                    }),
            ),
            32 => {
                surfaces = Some(Ok(SurfaceFindings {
                    findings: vec![],
                    newer: None,
                }))
            }
            33 => surfaces = Some(Err(refused.errors.clone())),
            _ => unreachable!(),
        }
        let failed = op == 28 && surfaces.as_ref().unwrap().is_err();
        op = k::cli_advice_resume(
            kind,
            op,
            failed.into(),
            collection,
            !refused.errors.is_empty(),
            terminal,
        )
        .unwrap();
    }
    let compiled = crate::lowered::compile_loaded_lowered(
        cx,
        path,
        &root,
        file,
        sources,
        (
            mapped.into(),
            false,
            profile,
            false,
            contract_lower::ComponentTier::Frames,
        ),
        Some(&mut warnings),
        &mut refused,
    )
    .map(crate::lowered::ordinary);
    let syntax = !refused.errors.is_empty();
    assert_eq!(
        k::cli_advice_resume(
            kind,
            op,
            compiled.is_err().into(),
            collection,
            syntax,
            terminal
        )
        .unwrap(),
        0
    );
    let mut ranks = vec![0; warnings.len()];
    let mut data = Vec::new();
    let mut ends = Vec::new();
    let mut start = 0;
    let flush = |data: &[u8], ends: &[u32], dst: &mut [u8]| {
        let written = cli_k::ranking::cli_advice_ranks(data, ends, dst).unwrap();
        assert_eq!(usize::try_from(written).unwrap(), dst.len());
    };
    for (i, row) in warnings.iter().enumerate() {
        let bytes = row.id.len() + row.message.len();
        if data.len() + bytes > u32::MAX as usize || ends.len() + 2 > u32::MAX as usize {
            flush(&data, &ends, &mut ranks[start..i]);
            data.clear();
            ends.clear();
            start = i;
        }
        data.extend_from_slice(row.id.as_bytes());
        ends.push(data.len().try_into().unwrap());
        data.extend_from_slice(row.message.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    flush(&data, &ends, &mut ranks[start..]);
    let mut ids = vec![u32::MAX; ranks.len()];
    let mut result = [u32::MAX; 3];
    assert_eq!(
        k::cli_advice_publish(0, 1, 2, syntax, &ranks, &mut ids, &mut result).unwrap(),
        0
    );
    assert_eq!(result, [0, 1, 2]);
    let mut slots = warnings.into_iter().map(Some).collect::<Vec<_>>();
    let warnings = ids
        .into_iter()
        .take_while(|&i| i != u32::MAX)
        .map(|i| slots[i as usize].take().unwrap())
        .collect();
    Ok(Advised {
        compiled: (refused.join(compiled), warnings),
        surfaces: surfaces.unwrap(),
        clocks,
    })
}
