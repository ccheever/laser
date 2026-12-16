// The producer lends the complete type tree, including ordered enum
// names and action arities. No object address or Rust equality enters
// the projection. Occurrences are resolved by the K catalog.
fn type_ids<'a>(types: impl Iterator<Item = &'a [Ty]>) -> Vec<u32> {
    let mut items = vec![];
    let mut ends = vec![];
    for row in types {
        items.extend(row);
        ends.push(items.len() as u32);
    }
    let (facts, _loan) = crate::components::checked_values(items);
    let tokens: Vec<_> = facts.into_iter().map(|v| v[0]).collect();
    let mut ids = vec![0; ends.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_type_ids(&tokens, &ends, &mut ids).unwrap(),
        0
    );
    ids
}
