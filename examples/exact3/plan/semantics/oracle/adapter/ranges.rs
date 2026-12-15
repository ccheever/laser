// Expose fields in row order. The K visitor chooses the traversal order.
fn resource_ranges(p: &mut Plan) -> impl Iterator<Item = &mut Bytes> {
    p.resources
        .iter_mut()
        .flat_map(|r| {
            [
                &mut r.initial,
                &mut r.initial_args,
                &mut r.placeholder_value,
            ]
        })
        .chain(p.routes.iter_mut().map(|r| &mut r.pages_args))
}
fn byte_ranges(p: &mut Plan) -> Vec<u64> {
    resource_ranges(p)
        .map(|b| b.offset as u64 | ((b.len as u64) << 32))
        .collect()
}
