fn design_lits(e: &Expr, templates: bool) -> (u32, Vec<&Expr>) {
    let (nodes, items) = super::design_packet::leaf_rows(e);
    let mut output = vec![0; items.len()];
    let result = crate::ffi::cl_theme_scan_literals(
        &nodes,
        (items.len() - 1).try_into().unwrap(),
        templates,
        &mut vec![0; items.len()],
        &mut output,
    )
    .unwrap();
    assert_ne!(result, u64::MAX);
    (
        (result >> 32) as u32,
        output[..result as u32 as usize]
            .iter()
            .map(|i| items[*i as usize])
            .collect(),
    )
}

fn design_unique(literals: Vec<(String, Span, bool)>) -> Vec<(String, Span, bool)> {
    let (_, first) =
        super::design_packet::keys(literals.iter().map(|e| (e.0.as_str(), 2 + u8::from(e.2))));
    let mut source: Vec<_> = literals.into_iter().map(Some).collect();
    first
        .into_iter()
        .map(|i| source[i].take().unwrap())
        .collect()
}
