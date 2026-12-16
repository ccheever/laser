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
    let mut pool = Vec::new();
    let mut ends = Vec::new();
    let mut strict = Vec::new();
    for (text, _, priority) in &literals {
        pool.extend_from_slice(text.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
        strict.push(u8::from(*priority));
    }
    let n = literals.len();
    let mut keep = vec![0; n];
    let count = crate::ffi::cl_theme_literal_owners(
        0,
        &pool,
        &ends,
        &strict,
        &mut vec![0; 8 * n],
        &mut vec![0; 4 * n],
        &mut keep,
    )
    .unwrap();
    assert_ne!(count, u32::MAX);
    let result: Vec<_> = literals
        .into_iter()
        .zip(keep)
        .filter_map(|(row, k)| (k == 1).then_some(row))
        .collect();
    assert_eq!(result.len(), count as usize);
    result
}
