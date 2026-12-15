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
pub fn block_capture(src: &str, required: bool) -> (u32, usize, u32, Vec<usize>, Vec<[u32; 4]>, String) {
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
    let reason = result.as_ref().err().map(|e| e.message.clone()).unwrap_or_default();
    (code, p.pos, p.opt_seq, result.unwrap_or_default(), events, reason)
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

/// Parser messages are private. Pass the original lexical inputs to
/// unchanged methods and return only the observable refusal and position.
pub fn name_capture(src: &str, mode: usize) -> (String, usize) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    let state = if mode == 3 { "derive" } else { "state" };
    let msg = match mode {
        0 => names::timer_hint("timer", &p.tokens),
        1 => names::timer_hint("interval", &p.tokens),
        2 | 3 | 4 | 5 => p
            .type_annotation(
                state,
                "count",
                match mode {
                    2 => ":",
                    4 => "as none",
                    _ => "as",
                },
            )
            .err()
            .map(|e| e.message)
            .unwrap_or_default(),
        6 | 7 => match p.persist_word(if mode == 6 { "state" } else { "derive" }, "count") {
            Ok(Some(_)) => "persist".into(),
            Ok(None) => String::new(),
            Err(e) => e.message,
        },
        8 => {
            p.next();
            p.skip_newlines();
            p.continued_expression::<()>("syntax-expected-declaration")
                .map(|r| r.unwrap_err().message)
                .unwrap_or_default()
        }
        9 => {
            p.next();
            p.on_its_line("derive")
                .err()
                .map(|e| e.message)
                .unwrap_or_default()
        }
        10 => {
            if p.platform_attr_ahead() {
                let (name, span) = p.platform_attr_name();
                format!("{} {}", name, span.end_col)
            } else {
                String::new()
            }
        }
        _ => unreachable!(),
    };
    (msg, p.pos)
}

/// Snapshot rejected tokens without changing the parser's diagnostic path.
pub fn expectation_capture(src: &str, mode: usize) -> (usize, String, String) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    if mode == 7 {
        p.next();
    }
    if mode == 8 {
        p.next();
        p.skip_newlines();
    }
    let result = match mode {
        0 | 8 => return (p.pos, String::new(), describe(p.peek_kind())),
        1 => p.expect_punct(":").map(|_| ()),
        2 => p.expect_word("from").map(|_| ()),
        3 => p.case_word("some").map(|_| ()),
        4 => p.case_word("none").map(|_| ()),
        5 => p.ident().map(|_| ()),
        6 | 7 => p.newline(),
        _ => unreachable!(),
    };
    match result {
        Ok(_) => (p.pos, String::new(), String::new()),
        Err(e) => (p.pos, e.id.to_string(), e.message),
    }
}

/// Render the original duplicate diagnostics for explicit names.
pub fn duplicates_capture(words: &[&str]) -> (u32, String, String) {
    let attrs: Vec<_> = words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let span = Span::point(i as u32 + 1, 3);
            Attr {
                name: w.to_string(),
                value: Expr::None(span),
                span,
                written: true,
            }
        })
        .collect();
    let msg = duplicate::<()>("component", words[0], Span::point(2, 3), Span::point(1, 3))
        .unwrap_err()
        .message;
    match names::unique_attrs(&attrs, "Node") {
        Ok(()) => (0, String::new(), msg),
        Err(e) => (e.span.line, e.message, msg),
    }
}

/// Observe the unchanged declaration loop, including the cursor on
/// early exit and grammar events left behind by disabled declarations.
pub fn declaration_capture(
    src: &str,
    recover: bool,
) -> (Result<File, Partial>, usize, Vec<[u32; 4]>) {
    let (tokens, _, errors) = Lexer::tokenize_with_raw(src, Span::point(1, 1));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    p.cst = Some(blocks::CstSink::default());
    let result = p.declarations(recover, false);
    let events = p
        .cst
        .unwrap()
        .events
        .into_iter()
        .map(|e| [e.start_raw, e.end_raw, e.kind as u32, e.seq])
        .collect();
    (result, p.pos, events)
}

/// Original call parser after the opening parenthesis. Return the
/// expression positions and nesting state even on a missing delimiter.
pub fn args_capture(
    src: &str,
) -> (
    Result<Vec<Expr>, SyntaxError>,
    usize,
    usize,
    Vec<(Span, Span)>,
) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    p.expect_punct("(").unwrap();
    let args = p.call_args();
    (args, p.pos, p.last, p.expression_ranges)
}

/// The nonzero source occurrence assigned by record_expression.
pub fn arg_position(arg: &Expr) -> u32 {
    arg.expression_id().unwrap().get()
}

/// Position and optional refusal after the else keyword.
pub fn after_else_capture(src: &str) -> (usize, Option<SyntaxError>) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 1).unwrap(), src);
    p.expect_word("else").unwrap();
    let result = p.after_else("if");
    (p.pos, result.err())
}

/// Input ranges collected by the grammar before the line projection.
pub fn margin_capture(src: &str) -> Vec<(Span, Span, Span)> {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 47));
    assert!(errors.is_empty());
    let mut parser = Parser::for_file(tokens, src);
    let _ = parser.file_all_raw();
    parser.margin_ranges
}

/// Observe the error and edit paired by the original parser method.
pub fn retired_capture(replacement: &str) -> (SyntaxError, (Span, Span, String)) {
    let mut p = Parser::new(Lexer::tokenize("when", 1).unwrap());
    let at = p.peek().span;
    p.retired_view(at, replacement);
    assert_eq!((p.retired.len(), p.edits.len()), (1, 1));
    (
        p.retired.pop().unwrap(),
        crate::migrate::unpack(p.edits.pop().unwrap()),
    )
}

/// Feed one pending call into the original file-finalization pass.
/// Declaration parsing, hidden-name lookup, deferral and edit publication
/// all run in the existing parser.
pub fn resolve_capture(
    name: &str,
    declared: bool,
    hidden: bool,
    host: bool,
    in_block: bool,
    method: bool,
) -> (Vec<SyntaxError>, Vec<Deferred>, Vec<String>) {
    let mut s = String::from("fn unrelated() -> number = 1\n");
    if declared {
        s.push_str(&format!("fn {name}() -> number = 2\n"));
    }
    if host {
        s.push_str("component App\n  members \"./m.contract\"\n  view\n    text \"ok\"\n");
    }
    let mut p = Parser::for_file(Lexer::tokenize(&s, 1).unwrap(), &s);
    let span = Span::point(47, 3);
    for key in [
        "unrelated".to_owned(),
        if hidden {
            name.to_owned()
        } else {
            format!("{name}X")
        },
    ] {
        p.hidden.push(Hidden {
            name: key,
            kind: "fn".into(),
            component: None,
            lines: None,
        });
    }
    if method {
        p.methods.push((name.into(), span, in_block));
    } else {
        let err = SyntaxError {
            id: "syntax-method-form",
            message: "captured free call".into(),
            span,
        };
        let edits = ["first", "second"]
            .map(|s| crate::migrate::Edit::new(span, span, s))
            .into();
        p.free.push((name.into(), err, edits, in_block));
    }
    let (file, errors) = match p.file_all_raw() {
        Ok(file) => (file, vec![]),
        Err(partial) => (
            *partial.file.expect("expected partial root"),
            partial.errors,
        ),
    };
    assert!(errors.iter().all(|e| e.span == span), "{s:?} {errors:?}");
    assert!(p.free.is_empty() && p.methods.is_empty());
    let edits = p
        .edits
        .into_iter()
        .map(|e| crate::migrate::unpack(e).2)
        .collect();
    (errors, file.deferred, edits)
}

/// Observe file close with queued refusals in a known insertion order.
/// The parser never sees a lexical error or recovers a declaration here.
pub fn close_capture(input: Vec<SyntaxError>) -> Vec<SyntaxError> {
    let mut p = Parser::for_file(Lexer::tokenize("", 1).unwrap(), "");
    p.retired = input;
    match p.file_all_raw() {
        Ok(_) => vec![],
        Err(partial) => {
            assert!(partial.file.is_some());
            partial.errors
        }
    }
}

/// Invoke the unchanged style and keyframe grammar, including child
/// expression parsing. Expose token IDs for the resulting attribute rows.
pub fn literal_capture(
    src: &str,
    context: &str,
) -> (usize, Result<Vec<[usize; 3]>, SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 51));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    let result = p.literal_line(context).map(|attrs| {
        attrs.into_iter().map(|attr| {
            assert!(attr.written);
            let head = p.tokens.iter().position(|t| t.span == attr.span).unwrap();
            assert_eq!(p.tokens[head].kind, TokenKind::Ident(attr.name));
            let tag = match attr.value {
                Expr::Number(..) => 0,
                Expr::Str(..) => 1,
                Expr::Bool(..) => 3,
                Expr::Ident(..) => 7,
                _ => unreachable!(),
            };
            let last = p.tokens.iter().position(|t| t.span == attr.value.span()).unwrap();
            [head, tag, last + 1]
        }).collect()
    });
    (p.pos, result)
}

/// Observe complete declarations with elementary parameter types and
/// bodies. Keep the original parser position on every refusal.
pub fn signature_capture(
    src: &str,
    action: bool,
) -> (usize, Result<Vec<[usize; 2]>, SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 83));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    let params = if action {
        p.action("Screen").map(|x| x.params)
    } else {
        p.fn_decl().map(|x| x.params)
    };
    let rows = params.map(|params| {
        params.into_iter().map(|param| {
            let name = p.tokens.iter().position(|t| t.span == param.span).unwrap();
            assert_eq!(p.tokens[name].kind, TokenKind::Ident(param.name));
            [name, param.ty.is_some() as usize]
        }).collect()
    });
    (p.pos, rows)
}

/// Observe the first node, including an empty output after slashdash.
/// The parser itself chooses the child production and parses its body.
pub fn node_capture(src: &str, depth: usize) -> (bool, usize, Result<usize, SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 79));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    p.view_depth = depth;
    let continuation = p.at_continuation();
    let mut nodes = Vec::new();
    let result = p.node(&mut nodes).map(|()| match &nodes[..] {
        [Node::Element { .. }] => 1,
        [Node::Use { .. }] => 2,
        [Node::Children { .. }] => 3,
        [Node::When { .. }] if p.retired.is_empty() => 4,
        [Node::Each { .. }] if p.retired.is_empty() => 5,
        [Node::Match { .. }] | [Node::MatchArms { .. }] => 6,
        [Node::Empty(_)] => 7,
        [Node::Hole(_)] => 8,
        [Node::WithStyle { .. }] => 9,
        [Node::Section { .. }] | [Node::Slot { .. }] => 10,
        [] => 11,
        [Node::When { .. }] => 12,
        [Node::Each { .. }] => 13,
        _ => panic!("unexpected tree for {src:?}"),
    });
    assert_eq!(p.view_depth, depth);
    (continuation, p.pos, result)
}

/// Parse a complete action statement. Expose only the head's
/// discriminant, binding or command spelling, span and final cursor.
pub fn statement_capture(src: &str, depth: usize) -> (usize, Result<(usize, String, Span), SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 87));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    p.stmt_depth = depth;
    let result = p.stmt(Span::at(1, 1, 1, 87)).map(|stmt| match stmt {
        Stmt::Let { name, span, .. } => (0, name, span),
        Stmt::Assign { target, span, .. } => (1, target, span),
        Stmt::Command { name, span, .. } => (2, name, span),
        Stmt::Send { target, span, .. } => (3, target, span),
        Stmt::Refresh { target, span } => (4, target, span),
        Stmt::More { target, span } => (5, target, span),
        Stmt::Retry { target, span } => (6, target, span),
        Stmt::If { span, .. } => (7, String::new(), span),
        Stmt::Match { span, .. } | Stmt::MatchArms { span, .. } => (8, String::new(), span),
        _ => unreachable!(),
    });
    assert_eq!(p.stmt_depth, depth);
    (p.pos, result)
}

/// Observe the conditional chain and disabled alternative in the
/// original action parser. Record live arm sizes in source order.
pub fn branch_capture(src: &str, depth: usize) -> (usize, usize, Result<Vec<[usize; 3]>, SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 93));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    p.cst = Some(blocks::CstSink::default());
    p.stmt_depth = depth;
    let result = p.stmt(Span::at(1, 1, 1, 93)).map(|stmt| {
        let mut rows = vec![];
        let mut current = stmt;
        while let Stmt::If { span, then, mut otherwise, .. } = current {
            let at = p.tokens.iter().position(|t| t.span == span).unwrap();
            let nested = matches!(&otherwise[..], [Stmt::If { .. }]);
            rows.push([at, then.len(), if nested { 0 } else { otherwise.len() }]);
            if !nested { break; }
            current = otherwise.pop().unwrap();
        }
        rows
    });
    let disabled = p.cst.unwrap().events.iter()
        .filter(|event| matches!(event.kind, crate::cst::SyntaxKind::SlashdashItem)).count();
    assert_eq!(p.stmt_depth, depth);
    (p.pos, disabled, result)
}

/// Capture option or enum statement arms from the original parser.
pub fn match_capture(src: &str, depth: usize) -> (bool, usize, usize, usize, Result<(String, Vec<usize>), SyntaxError>) {
    let (tokens, errors) = Lexer::tokenize_recovering(src, Span::at(1, 1, 1, 97));
    assert!(errors.is_empty(), "{src:?} {errors:?}");
    let mut p = Parser::for_file(tokens, src);
    p.cst = Some(blocks::CstSink::default());
    p.stmt_depth = depth;
    // Fixtures use a one-token subject. The enums owner supplies this
    // predicate, independent of the action block and arm grammar.
    p.pos = 2;
    let multi = p.is_enum_match_ahead();
    p.pos = 0;
    let result = p.stmt(Span::at(1, 1, 1, 97)).map(|stmt| match stmt {
        Stmt::Match { some: (name, body), none, .. } => {
            (name, vec![8, body.len(), none.len()])
        }
        Stmt::MatchArms { arms, outcome, .. } => {
            assert!(outcome.is_none());
            let mut rows = vec![9, arms.len()];
            for arm in arms {
                rows.push(p.tokens.iter().position(|t| t.span == arm.span).unwrap());
                rows.push(arm.body.len());
            }
            (String::new(), rows)
        }
        _ => panic!("unexpected statement in {src:?}"),
    });
    let disabled = p.cst.unwrap().events.iter()
        .filter(|event| matches!(event.kind, crate::cst::SyntaxKind::SlashdashItem)).count();
    assert_eq!(p.stmt_depth, depth);
    let binder = p.names.names.get(&p.tokens[0].span)
        .map(|span| p.tokens.iter().position(|t| t.span == *span).unwrap())
        .unwrap_or(u32::MAX as usize);
    (multi, p.pos, disabled, binder, result)
}

/// Probe every pair of consumed prefixes, including abandoned markers.
pub fn interval_capture(src: &str) -> (Vec<u32>, Vec<[u32; 7]>) {
    let (tokens, _, _) = Lexer::tokenize_with_raw(src, Span::point(1,1));
    let raw = tokens.iter().map(|t| t.raw_idx.unwrap_or(u32::MAX)).collect();
    let mut p = Parser::for_file(tokens, src);
    p.cst = Some(blocks::CstSink::default());
    let mut rows = vec![];
    for start in 0..=p.tokens.len() {
        p.pos = start;
        let mark = p.mark();
        for end in 0..=p.tokens.len() {
            p.pos = end;
            let seq = p.cst.as_ref().unwrap().events.len();
            p.finish(mark, crate::cst::SyntaxKind::IndentBlock);
            let log = &p.cst.as_ref().unwrap().events;
            let mut row = [start as u32, end as u32, mark.map_or(u32::MAX, |m| m.0),
                seq as u32, u32::MAX, u32::MAX, u32::MAX];
            if let Some(item) = log.get(seq) {
                assert_eq!(item.seq as usize, seq);
                row[4..].copy_from_slice(&[item.start_raw, item.end_raw, item.kind as u32]);
            }
            rows.push(row);
        }
    }
    (raw,rows)
}
