fn use_contexts<'a>(
    view: &'a [Node],
    styles: &BTreeMap<&str, &[Attr]>,
    allow: bool,
) -> BTreeMap<&'a str, Vec<(Span, Option<ContextKey>)>> {
    let (pool, rows, fields, sites) = context_rows(view, styles);
    let mut keys = vec![0; sites.len()];
    let count =
        cl_ffi::ffi::cl_components_contexts(pool.as_bytes(), &rows, &fields, allow, &mut keys)
            .unwrap();
    assert_eq!(count as usize, sites.len());
    let mut out = BTreeMap::new();
    for ((name, span), key) in sites.into_iter().zip(keys) {
        let ctx = (key != u32::MAX).then_some(ContextKey {
            popover_child: key & 2 != 0,
            a11y_merged: key & 1 != 0,
        });
        out.entry(name).or_insert_with(Vec::new).push((span, ctx));
    }
    out
}
