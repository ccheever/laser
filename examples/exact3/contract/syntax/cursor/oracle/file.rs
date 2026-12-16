
// Thin projections in the integration copy. The parser owns the message
// allocations. K selects, sorts and truncates the row IDs to publish.
fn ordered_errors(lexed: Option<usize>, errors: Vec<SyntaxError>) -> Vec<SyntaxError> {
    let rows = errors
        .iter()
        .flat_map(|e| [e.span.line, e.span.col, syntax_ffi::cs_p_retired_id(e.id.as_bytes()).unwrap() as u32])
        .collect::<Vec<_>>();
    let mut order = vec![0; errors.len()];
    let result = match lexed {
        Some(count) => syntax_ffi::cs_p_merge_refusals(count.try_into().unwrap(), &rows, &mut order),
        None => syntax_ffi::cs_p_file_refusals(&rows, &mut order),
    }
    .unwrap();
    assert_eq!(result.status, 0);
    let mut slots = errors.into_iter().map(Some).collect::<Vec<_>>();
    order[..result.value as usize]
        .iter()
        .map(|&i| slots[i as usize].take().unwrap())
        .collect()
}
