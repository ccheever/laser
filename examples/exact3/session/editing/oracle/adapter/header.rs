fn header_end(text: &str, head: Span, last_line: u32) -> Option<Span> {
    let mut capacity = 128;
    loop {
        let point = k::ses_edit_header(
            text.as_bytes(),
            head.line,
            head.col,
            head.end_col,
            head.source_id,
            last_line,
            &mut vec![0; capacity * 4],
            &mut vec![0; capacity * 11],
            &mut vec![0; capacity * 7],
            &mut vec![0; capacity * 4],
            &mut vec![0; capacity],
        )
        .unwrap();
        match point {
            0 => return None,
            u64::MAX => capacity *= 2,
            _ => return Some(Span::point((point >> 32) as u32, point as u32)),
        }
    }
}
