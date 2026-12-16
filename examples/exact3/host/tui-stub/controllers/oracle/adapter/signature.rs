pub fn source_signature(plan: &Plan, source: &str) -> Option<(Vec<TypesId>, TypesId)> {
    let mut names = Vec::new();
    let mut rows = Vec::new();
    for row in &plan.sources {
        names.extend(plan.str(row.name).as_bytes());
        rows.extend([
            u32::try_from(names.len()).unwrap(),
            row.params.start,
            row.params.len,
            row.ty.0,
        ]);
    }
    let params: Vec<_> = plan.source_params.iter().map(|p| p.ty.0).collect();
    let mut dst = vec![0; params.len() + 1];
    let n = crate::tui_abi::ffi::tui_signature(&names, &rows, &params, source.as_bytes(), &mut dst)
        .unwrap();
    assert_ne!(n, u32::MAX);
    (n != 0).then(|| {
        (
            dst[1..n as usize].iter().copied().map(TypesId).collect(),
            TypesId(dst[0]),
        )
    })
}
