fn anatomy_selection<'a>(file: &'a File, components: &'a [Component]) -> (Vec<u8>, Vec<(&'a Component, &'a str)>) {
    let t = AnatomyNames::new(file, components);
    let mut flags = vec![0; components.len()];
    let mut rows = vec![0; components.len()];
    let count = cl_ffi::cl_anatomy_membership(
        &t.text, &t.ends, &t.packages, &t.exports, &t.names, &t.identities,
        &t.slots, &t.parts, &mut flags, &mut rows,
    ).unwrap();
    let selected = rows[..count as usize].iter().map(|&row| {
        (&components[(row >> 32) as usize], t.strings[row as u32 as usize])
    }).collect();
    (flags, selected)
}
