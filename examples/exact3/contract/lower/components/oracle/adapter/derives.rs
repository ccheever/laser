fn derive_plan<'a>(c: &'a Component, reads: &mut BTreeSet<&'a str>) -> (Vec<usize>, usize) {
    let (names, flags, defs, refs, binds) = derive_rows(c, reads);
    let mut sorted = vec![0; refs.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_ordered(&defs, &refs, &mut vec![0; refs.len() / 3], &mut sorted)
            .unwrap(),
        0
    );
    let mut result = vec![0; 2 + names.len() + c.derives.len()];
    let status =
        cl_ffi::ffi::cl_components_derives(&flags, &defs, &sorted, &binds, &mut result).unwrap();
    assert_eq!(status, 0);
    let (mask, order) = result[2..].split_at(names.len());
    reads.extend(
        names
            .into_iter()
            .zip(mask)
            .filter(|p| *p.1 != 0)
            .map(|p| p.0),
    );
    (
        order[..result[1] as usize]
            .iter()
            .map(|&i| i as usize)
            .collect(),
        result[0] as usize,
    )
}
fn component_reads(c: &Component) -> (BTreeSet<&str>, Vec<usize>) {
    let mut reads = initial_reads(c);
    let (order, _) = derive_plan(c, &mut reads);
    (reads, order)
}
fn derive_depth(c: &Component) -> usize {
    derive_plan(c, &mut initial_reads(c)).1
}
