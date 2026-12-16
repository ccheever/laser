fn count_ident_reads_in_nodes(nodes: &[Node], name: &str) -> usize {
    let events = crate::attribute_projection::read_input(nodes);
    let capacity = events.offsets.len().checked_mul(4).unwrap();
    let mut scopes = vec![0; capacity.checked_add(7).unwrap()];
    let mut bindings = vec![0; capacity];
    let n=cl_ffi::cl_attributes_reads(&events.data,name.as_bytes(),&mut scopes,&mut bindings).unwrap();
    assert_ne!(n,u32::MAX);
    n as usize
}
