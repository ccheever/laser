pub fn source_signature(plan: &Plan, source: &str) -> Option<(Vec<TypesId>, TypesId)> {
    const PAGE: usize = 64 * 1024;
    if plan.sources.len() > PAGE / 4 || plan.source_params.len() >= PAGE || source.len() > PAGE {
        return paged_signature(plan, source);
    }
    let mut session = wire_session();
    let mut bytes = 0;
    for row in &plan.sources {
        let name = plan.str(row.name).as_bytes();
        if name.len() > PAGE - bytes {
            return paged_signature(plan, source);
        }
        bytes += name.len();
        assert!(
            session
                .source(0, name, row.params.start, row.params.len, row.ty.0)
                .unwrap()
        );
    }
    let mut keys = vec![0; bytes];
    let mut rows = vec![0; plan.sources.len() * 4];
    assert!(session.schema(0, &mut keys, &mut rows).unwrap());
    let params: Vec<_> = plan.source_params.iter().map(|p| p.ty.0).collect();
    let mut dst = vec![0; params.len() + 1];
    let n = crate::tui_abi::ffi::tui_signature(&keys, &rows, &params, source.as_bytes(), &mut dst)
        .unwrap();
    assert_ne!(n, u32::MAX);
    (n != 0).then(|| {
        (
            dst[1..n as usize].iter().copied().map(TypesId).collect(),
            TypesId(dst[0]),
        )
    })
}

fn paged_signature(plan: &Plan, source: &str) -> Option<(Vec<TypesId>, TypesId)> {
    // Each loan represents one portion of a row. A mismatching prefix
    // skips the row without touching its parameter span.
    const PAGE: usize = 64 * 1024;
    fn lookup(name: &[u8], key: &[u8], params: &[u32], result: u32) -> Option<Vec<u32>> {
        let mut session = wire_session();
        assert!(
            session
                .source(0, name, 0, params.len() as u32, result)
                .unwrap()
        );
        let mut keys = vec![0; name.len()];
        let mut rows = [0; 4];
        assert!(session.schema(0, &mut keys, &mut rows).unwrap());
        let mut dst = vec![0; params.len() + 1];
        let n = crate::tui_abi::ffi::tui_signature(&keys, &rows, params, key, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        (n != 0).then_some(dst)
    }
    'rows: for row in &plan.sources {
        let mut name = plan.str(row.name);
        let mut key = source;
        loop {
            let a = name.floor_char_boundary(name.len().min(PAGE));
            let b = key.floor_char_boundary(key.len().min(PAGE));
            if lookup(&name.as_bytes()[..a], &key.as_bytes()[..b], &[], row.ty.0).is_none() {
                continue 'rows;
            }
            name = &name[a..];
            key = &key[b..];
            if name.is_empty() && key.is_empty() {
                break;
            }
        }
        let start = row.params.start as usize;
        let mut ids = Vec::new();
        let mut rest = &plan.source_params[start..start + row.params.len as usize];
        loop {
            let (page, tail) = rest.split_at(rest.len().min(PAGE));
            let params: Vec<_> = page.iter().map(|p| p.ty.0).collect();
            let dst = lookup(&[], &[], &params, row.ty.0).unwrap();
            ids.extend(dst[1..].iter().copied().map(TypesId));
            if tail.is_empty() {
                return Some((ids, TypesId(dst[0])));
            }
            rest = tail;
        }
    }
    None
}
