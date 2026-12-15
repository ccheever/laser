pub(super) fn check_placements(
    collections: &Collections,
    expanded: &Expanded,
    file: &File,
) -> Result<(), TypeError> {
    let v = place_input::Loan::new(collections, expanded, file);
    let (i, out) = crate::co::plan(k::ct_collections_placements, &v.p, &v.pool);
    if i == 0 {
        return Ok(());
    }
    err(
        "type-collection-window",
        String::from_utf8(out).unwrap(),
        v.sites[i as usize - 1],
    )
}
