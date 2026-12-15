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

/// Block with an ordinary identifier item production and observable
/// synthetic binder allocations, including ones from discarded paths.
pub fn block_capture(src: &str, required: bool) -> (u32, usize, u32, Vec<usize>, Vec<[u32; 4]>) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    let at = p.next().span;
    p.cst = Some(blocks::CstSink::default());
    let item = |p: &mut Parser<'_>| -> R<usize> {
        let start = p.pos;
        let _ = p.fresh_opt_var();
        p.ident()?;
        p.item_end()?;
        Ok(start)
    };
    let result = if required {
        p.required_block_or_brace(at, "body", item)
    } else {
        p.block_or_brace(item)
    };
    let code = match &result {
        Ok(_) => 0,
        Err(e) => match e.id {
            "syntax-expected-name" if e.message.contains(" is reserved") => 9,
            "syntax-expected-name" => 10,
            "syntax-expected-newline" => 11,
            "syntax-legacy-brace-block" => 12,
            "syntax-empty-block" => 13,
            other => panic!("unrecognized {other}"),
        },
    };
    let events = p
        .cst
        .unwrap()
        .events
        .into_iter()
        .map(|e| [e.start_raw, e.end_raw, e.kind as u32, e.seq])
        .collect();
    (code, p.pos, p.opt_seq, result.unwrap_or_default(), events)
}

/// Inputs to the diagnostic merge. Only expose the two independent
/// input streams here. The original public crate computes the output.
pub fn diagnostic_streams(src: &str) -> (usize, Vec<SyntaxError>) {
    let (tokens, lex) = Lexer::tokenize_recovering(src, Span::point(1, 1));
    let mut errors: Vec<_> = lex.into_iter().map(SyntaxError::from).collect();
    let n = errors.len();
    let mut p = Parser::for_file(tokens, src);
    if let Err(partial) = p.file_all_raw() {
        errors.extend(partial.errors);
    }
    (n, errors)
}
