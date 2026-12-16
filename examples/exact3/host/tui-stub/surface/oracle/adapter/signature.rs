pub fn source_signature(plan: &Plan, source: &str) -> Option<(Vec<TypesId>, TypesId)> {
    let mut session = wire_session();
    let mut bytes = 0;
    for row in &plan.sources {
        let name = plan.str(row.name).as_bytes();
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
