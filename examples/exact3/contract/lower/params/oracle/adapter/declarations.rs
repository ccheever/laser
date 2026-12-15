fn variable_projection(
    names: &[String],
    kinds: Option<&[forma::Kind]>,
    reused: bool,
) -> Vec<(String, Option<forma::Kind>)> {
    let data = cl_ffi::pairs(names.iter().map(|s| (s.as_str(), "")));
    let mut rows = vec![0; names.len() * 2];
    let count = kinds.map_or(u32::MAX, |k| u32::try_from(k.len()).unwrap());
    let n = cl_ffi::cl_var_tokens_tokens_from_parsed(&data, count, reused, &mut rows).unwrap();
    cl_ffi::trace_once!("var_tokens::Tokens::from_parsed selection");
    rows[..2 * n as usize]
        .chunks_exact(2)
        .map(|row| {
            let kind = kinds.and_then(|k| k.get(row[1] as usize)).copied();
            (names[row[0] as usize].clone(), kind)
        })
        .collect()
}
