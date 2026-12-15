fn diagnostics(ds: &[Diagnostic]) -> String {
    let mut pool = Vec::new();
    let mut rows = Vec::new();
    for d in ds {
        let text = d.to_string();
        for item in [d.file.as_str(), d.fault.id, &d.fault.at, &d.fault.message, &text] {
            pool.extend_from_slice(item.as_bytes());
            rows.push(u32::try_from(pool.len()).expect("diagnostic text exceeds ABI"));
        }
        rows.extend([d.pos.line, d.pos.col]);
    }
    let mut dst = vec![0; 2 + ds.len() * 112 + pool.len() * 6];
    let size = st_k::st_diagnostics(&pool, &rows, &mut dst).unwrap();
    dst.truncate(usize::try_from(size).expect("invalid diagnostic projection"));
    String::from_utf8(dst).unwrap()
}
