fn header_end(text: &str, head: Span, last_line: u32) -> Option<Span> {
    let mut capacity = 128usize;
    let limit = u32::MAX as usize;
    loop {
        let words = |width| capacity.saturating_mul(width).min(limit);
        let point = k::ses_edit_header(
            text.as_bytes(),
            head.line,
            head.col,
            head.end_col,
            head.source_id,
            last_line,
            &mut vec![0; words(4)],
            &mut vec![0; words(11)],
            &mut vec![0; words(7)],
            &mut vec![0; words(4)],
            &mut vec![0; capacity],
        )
        .unwrap();
        match point {
            0 => return None,
            u64::MAX => {
                assert!(capacity < limit);
                capacity = capacity.saturating_mul(2).min(limit);
            }
            _ => return Some(Span::point((point >> 32) as u32, point as u32)),
        }
    }
}
