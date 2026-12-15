fn use_contexts<'a>(
    view: &'a [Node],
    styles: &BTreeMap<&str, &[Attr]>,
    allow: bool,
) -> Vec<(&'a str, Span, u32)> {
    let (pool, rows, fields, sites) = context_rows(view, styles);
    let mut keys = vec![0; sites.len()];
    let count =
        cl_ffi::ffi::cl_components_contexts(pool.as_bytes(), &rows, &fields, allow, &mut keys)
            .unwrap();
    assert_eq!(count as usize, sites.len());
    sites
        .into_iter()
        .zip(keys)
        .map(|((name, sp), key)| (name, sp, key))
        .collect()
}
