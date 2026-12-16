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
    let tags_in: Vec<_> = folding
        .into_iter()
        .flat_map(|f| &f.tokens)
        .map(|t| t.kind as u8)
        .collect();
    let mut cache = vec![0; data.len() + 16 * names.len()];
    let mut selected = vec![0; 2 * names.len()];
    let size = cl_ffi::cl_var_tokens_names(
        &data,
        &tags_in,
        reused,
        &mut selected,
        &mut vec![0; cache.len()],
        &mut cache,
    )
    .unwrap() as usize;
    assert_eq!(&selected[..rows.len()], rows);
    let mut pos = 0;
    let result = kinds
        .into_iter()
        .map(|k| {
            let len = cl_ffi::FormaInput::word_at(&cache, pos) as usize;
            let kind = cl_ffi::FormaInput::word_at(&cache, pos + 4) as usize;
            pos += 8;
            let name = String::from_utf8(cache[pos..pos + len].to_vec()).unwrap();
            pos += len;
            let value = tags.get(k as usize).copied();
            assert_eq!(
                value.map_or("", forma::Kind::name).as_bytes(),
                &cache[pos..pos + kind]
            );
            pos += kind;
            (name, value)
        })
        .collect();
    assert_eq!(pos, size);
    result
}
