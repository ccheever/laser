/// Evaluate helpers on a scratch copy with their bodies unchanged.
pub fn method_capture(src: &str, name: &str, count: usize) -> Vec<(Span, Span, String)> {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    p.pos = 1 + p
        .tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::Punct(")"))
        .unwrap();
    p.method_edits(0, name, count)
        .into_iter()
        .map(crate::migrate::unpack)
        .collect()
}

/// Lazy indexing work and raw source bytes in the original spelling.
pub fn number_capture(src: &str) -> Vec<(Span, String, usize)> {
    let mut p = Parser::for_file(Lexer::tokenize_recovering(src, Span::point(1, 1)).0, src);
    let mut result = vec![];
    for i in 0..p.tokens.len() {
        let span = p.tokens[i].span;
        if matches!(p.tokens[i].kind, TokenKind::Number(_)) {
            let digits = p.number_spelling(span).to_owned();
            result.push((span, digits, p.lines.len()));
        }
    }
    result
}

/// All simple binder diagnostics, including the empty section hint.
pub fn hint_capture(word: &str) -> [String; 3] {
    [
        names::reserved_message(word),
        names::section_hint(word),
        names::stray(word),
    ]
}
