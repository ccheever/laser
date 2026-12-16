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
    let (runs, _loan) = crate::components::checked_shapes(items, Some(&ends));
    runs.chunks_exact(3).map(|row| row[0]).collect()
}
