fn atom_paint(input: &[u8]) -> String {
    let mut keys = vec![0; 2 * input.len()];
    let mut plan = vec![0; 2 * (input.len() / 9)];
    let mut selected = vec![0; 2 * input.len()];
    let count = cl_ffi::cl_styles_atom_paint(input, &mut keys, &mut plan, &mut selected).unwrap();
    crate::tags::record("atom_paint");
    assert_ne!(count, u32::MAX);
    selected.truncate(count as usize);
    crate::lower_decor_k::render(&selected)
}
