fn motion_projection(folding: &forma::Folding) -> Vec<(String, String)> {
    let kinds = cl_ffi::pairs(
        folding
            .tokens
            .iter()
            .map(|t| (t.kind.name(), if t.values.is_empty() { "" } else { "1" })),
    );
    let mut rows = vec![0; folding.tokens.len()];
    let n = cl_ffi::cl_motion_tokens(&kinds, &mut rows).unwrap();
    cl_ffi::trace_once!("motion::tokens selection");
    rows[..n as usize]
        .iter()
        .map(|&i| {
            let t = &folding.tokens[i as usize];
            (t.name.clone(), t.values[0].css())
        })
        .collect()
}
