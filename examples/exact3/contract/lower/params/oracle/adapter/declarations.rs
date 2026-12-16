fn variable_projection(
    names: &[String],
    folding: Option<&forma::Folding>,
    reused: bool,
) -> Vec<(String, Option<forma::Kind>)> {
    let data = cl_ffi::pairs(names.iter().map(|s| (s.as_str(), "")));
    let mut rows = vec![0; names.len() * 2];
    let count = folding.map_or(u32::MAX, |f| f.tokens.len().try_into().unwrap());
    let n =
        cl_ffi::cl_var_tokens_tokens_from_parsed(&data, count, reused, &mut rows).unwrap() as usize;
    rows.truncate(2 * n);
    let mut kinds = vec![u32::MAX; n];
    if let Some(f) = folding {
        let table = Folded::new(f);
        assert_eq!(
            cl_ffi::cl_var_tokens_kinds(
                &table.answers,
                table.head,
                &table.offsets,
                &rows,
                &mut kinds
            )
            .unwrap(),
            1
        );
    }
    cl_ffi::trace_once!("var_tokens::Tokens::from_parsed selection");
    use forma::Kind::*;
    let tags = [
        Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family,
    ];
    rows.chunks_exact(2)
        .zip(kinds)
        .map(|(row, k)| {
            (
                names[row[0] as usize].clone(),
                tags.get(k as usize).copied(),
            )
        })
        .collect()
}
