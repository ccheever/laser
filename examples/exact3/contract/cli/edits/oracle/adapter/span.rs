pub fn span_byte_range(text: &str, span: Span) -> Option<(usize, usize)> {
    let mut pair=[0;2];
    match cli_k::span::cli_span_byte_range(text.as_bytes(),span.line,span.col,span.end_col,&mut pair).unwrap() {
        0 => None,
        1 => Some((pair[0] as usize,pair[1] as usize)),
        e => panic!("invalid span loan {e}"),
    }
}
