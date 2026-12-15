fn describe(k: &TokenKind) -> String {
    let token = Token { kind: k.clone(), span: Span::point(1, 1), raw_idx: None };
    let (row, text) = Parser::encode_tokens(&[token]);
    let mut dst = vec![0; text.len() + 512];
    let n = syntax_ffi::cs_p_spelling(&row, &text, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn duplicate<T>(what: &str, name: &str, span: Span, first: Span) -> R<T> {
    let mut dst = vec![0; what.len() + name.len() + 96];
    let n = syntax_ffi::cs_p_repeated(
        first.line, first.col, what.as_bytes(), name.as_bytes(), &mut dst,
    ).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    Err(SyntaxError {
        id: "syntax-duplicate-declaration",
        message: String::from_utf8(dst).unwrap(),
        span,
    })
}
