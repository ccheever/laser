fn count_ident_reads_in_nodes(nodes: &[Node], name: &str) -> usize {
    let s = crate::attribute_projection::read_input(nodes);
    let mut flags = vec![0; s.offsets.len()];
    let mut ends = vec![0; s.offsets.len()];
    let n = cl_ffi::cl_attributes_reads(&s.data, name.as_bytes(), &mut flags, &mut ends).unwrap();
    assert_ne!(n, u32::MAX);
    n as usize
}
