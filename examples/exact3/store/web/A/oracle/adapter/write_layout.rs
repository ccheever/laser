// The read projection has no representation for Some(Ref { file: 0, .. }).
// Keep its prefix intact and append the Option discriminant for writes.
fn write_layout_loan(layout: &runs::Layout) -> Vec<u64> {
    let mut fields = layout_loan(layout);
    fields.push(u64::from(layout.list.root.is_some()));
    fields
}
