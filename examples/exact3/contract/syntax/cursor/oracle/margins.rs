fn publish_margins(file: &mut File, src: &str, ranges: &[(Span, Span, Span)]) {
    let rows = ranges.iter().flat_map(|(key, a, b)| [
        key.line, key.col, key.end_col, key.source_id, a.line, a.col,
        a.end_col, a.source_id, b.line, b.end_col,
    ]).collect::<Vec<_>>();
    let mut lines = Vec::new();
    let mut bytes = vec![0; 128];
    let mut values = vec![0; 5 * ranges.len()];
    let count = loop {
        let r = syntax_ffi::cs_p_margin_map(
            src.as_bytes(), &rows, &mut lines, &mut values, &mut bytes,
        ).unwrap();
        match r.status {
            0 => break r.value as usize,
            3 => lines.resize(64.max(lines.len() * 2), 0),
            6 => bytes.resize(2 * bytes.len(), 0),
            _ => panic!("invalid margin loan"),
        }
    };
    file.names.margin_values.extend(values.chunks_exact(5).take(count).map(|row| {
        let key = ranges[row[0] as usize].0;
        let span = Span { end_col: row[2], ..ranges[row[1] as usize].1 };
        let text = std::str::from_utf8(&bytes[row[3] as usize..row[4] as usize]).unwrap();
        (key, (span, Box::<str>::from(text)))
    }));
}
