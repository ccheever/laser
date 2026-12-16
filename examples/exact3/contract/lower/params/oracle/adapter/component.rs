fn component_leaf(
    identity: &str,
    label: &str,
    declared: &[String],
    text: &str,
    flags: u32,
    edge: u32,
) -> (String, Vec<String>) {
    let mut names = Vec::new();
    let ends = declared
        .iter()
        .map(|s| {
            names.extend_from_slice(s.as_bytes());
            u32::try_from(names.len()).unwrap()
        })
        .collect::<Vec<_>>();
    let bound = text.len() / 7;
    let mut rows = vec![0; 1 + bound];
    let mut dst = vec![
        0;
        4 * text.len()
            + bound
                * (512 + identity.len() + label.len() + names.len() + 2 * ends.len())
    ];
    let count = cl_ffi::cl_params_component(
        identity.as_bytes(),
        label.as_bytes(),
        &names,
        &ends,
        text.as_bytes(),
        flags,
        edge,
        &mut vec![0; 1 + 2 * bound],
        &mut vec![0; 64 + label.len()],
        &mut dst,
        &mut rows,
    )
    .unwrap() as usize;
    assert!(count <= bound);
    let value = String::from_utf8(dst[..rows[0] as usize].to_vec()).unwrap();
    let messages = rows[..=count]
        .windows(2)
        .map(|w| String::from_utf8(dst[w[0] as usize..w[1] as usize].to_vec()).unwrap())
        .collect();
    (value, messages)
}
