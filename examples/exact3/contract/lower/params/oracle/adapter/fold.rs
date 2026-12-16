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
    rows.truncate(n as usize);
    let table = Folded::new(folding);
    let mut ranges = vec![0; 4 * rows.len()];
    assert_eq!(
        cl_ffi::cl_motion_timing(&table.answers, table.head, &rows, &mut ranges).unwrap(),
        1
    );
    let field =
        |a: u32, b: u32| String::from_utf8(table.answers[a as usize..b as usize].to_vec()).unwrap();
    let mut bytes = vec![0; table.answers.len()];
    let n = cl_ffi::cl_motion_names(&table.answers, table.head, &mut bytes).unwrap() as usize;
    assert!(n <= bytes.len());
    let mut p = 0;
    let pairs = ranges
        .chunks_exact(4)
        .map(|r| {
            let a = cl_ffi::FormaInput::word_at(&bytes, p) as usize;
            let b = cl_ffi::FormaInput::word_at(&bytes, p + 4) as usize;
            p += 8;
            let name = String::from_utf8(bytes[p..p + a].to_vec()).unwrap();
            p += a;
            let css = String::from_utf8(bytes[p..p + b].to_vec()).unwrap();
            p += b;
            assert_eq!(&name, &field(r[0], r[1]));
            assert_eq!(&css, &field(r[2], r[3]));
            (name, css)
        })
        .collect();
    assert_eq!(p, n);
    pairs
}
