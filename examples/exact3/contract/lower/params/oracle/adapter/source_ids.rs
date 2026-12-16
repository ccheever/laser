fn class_sources(
    decls: &[u32],
    raw: &[u32],
    uses: &[u32],
    queries: &[u32],
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut slots = vec![0; uses.len() * 2 + 2];
    let mut owners = vec![0; decls.len() / 3];
    let mut attrs = vec![0; raw.len()];
    let mut hits = vec![0; queries.len()];
    let ok = cl_ffi::cl_params_styles(
        decls,
        raw,
        uses,
        queries,
        &mut slots,
        &mut owners,
        &mut attrs,
        &mut hits,
    )
    .unwrap();
    assert_eq!(ok, 1);
    (owners, attrs, hits)
}
fn occurrence_ids(tree: &[u32], edits: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let mut flags = vec![0; tree.len() / 3];
    let mut ids = vec![0; edits.len() / 2];
    let ok = cl_ffi::cl_params_visits(tree, edits, &mut flags, &mut ids).unwrap();
    assert_eq!(ok, 1);
    (flags, ids)
}
