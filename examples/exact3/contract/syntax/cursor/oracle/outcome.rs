pub(crate) fn parsed_with_edits(src: &str, source_id: u32) -> (Result<File, Partial>, Vec<Edit>) {
    parsed_with_edits_mode(src, source_id, true)
}

pub(crate) fn parsed_with_edits_mode(
    src: &str, source_id: u32, normalize: bool,
) -> (Result<File, Partial>, Vec<Edit>) {
    let (tokens, lexed) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, source_id));
    let mut state = [0; 9];
    let request = syntax_ffi::cs_p_file_request(
        normalize, source_id, tokens.len().try_into().unwrap(), lexed.len().try_into().unwrap(), &mut state,
    ).unwrap();
    let mut p = Parser::from_loan(tokens, src, request);
    let mut parsed = match request {
        1 => p.file_all(),
        2 => p.file_all_raw(),
        _ => unreachable!(),
    };
    let failed = parsed.is_err();
    let file = match &mut parsed {
        Ok(file) => Some(file),
        Err(partial) => partial.file.as_deref_mut(),
    };
    let handle = file.as_ref().map_or(u32::MAX, |_| 0);
    let result = syntax_ffi::cs_p_recovery_result(
        state[4], handle, p.margin_ranges.len().try_into().unwrap(),
    ).unwrap();
    let reply = syntax_ffi::cs_p_session_finish(
        request, p.pos.try_into().unwrap(), handle, result.value, p.edits.len().try_into().unwrap(),
        failed, &mut state,
    ).unwrap();
    if state[6] != 0 {
        publish_margins(file.unwrap(), src, &p.margin_ranges[..state[6] as usize]);
    }
    p.edits.truncate(state[7] as usize);
    match (reply, result.status) {
        (8, 0) => (parsed, p.edits),
        (6, 1) => {
            let mut rows: Vec<_> = lexed.into_iter().map(SyntaxError::from).collect();
            let hidden = match parsed {
                Ok(_) => Vec::new(),
                Err(partial) => {
                    rows.extend(partial.errors);
                    partial.hidden
                }
            };
            let errors = ordered_errors(Some(state[4] as usize), rows);
            (Err(Partial { file: None, errors, hidden }), p.edits)
        }
        _ => unreachable!(),
    }
}

pub(crate) fn attribute_value_end(tokens: &[Token], start: usize) -> R<Span> {
    let mut state = [0; 9];
    let count = tokens.len().try_into().unwrap();
    let head = start.try_into().unwrap();
    let request = syntax_ffi::cs_p_session_open(4, 0, count, head, 0, &mut state).unwrap();
    let mut p = Parser::new(tokens.to_vec());
    p.pos = syntax_ffi::cs_p_attribute_boundary(head, count, u32::MAX).unwrap() as usize;
    assert_eq!(p.pos, state[2] as usize);
    let parsed = match request {
        4 => p.attr_value(),
        _ => unreachable!(),
    };
    let reply = syntax_ffi::cs_p_session_finish(
        request, p.pos.try_into().unwrap(), u32::MAX, 0, 0, parsed.is_err(), &mut state,
    ).unwrap();
    match (reply, parsed) {
        (11, Err(error)) => Err(error),
        (10, Ok(_)) => Ok(p.tokens[state[2] as usize].span),
        _ => unreachable!(),
    }
}

