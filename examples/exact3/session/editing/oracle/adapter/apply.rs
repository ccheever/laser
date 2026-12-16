fn edit_span_words(at: Span) -> [u32; 4] {
    [at.line, at.col, at.end_col, at.source_id]
}

fn edit_apply_text(code: u32, id: &str, property: &str, value: &str, head: Span) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = k::ses_edit_apply_text(
            code,
            id.as_bytes(),
            property.as_bytes(),
            value.as_bytes(),
            head.line,
            head.col,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

fn edit_node_words(file: &File) -> Vec<u32> {
    let mut words = vec![];
    for node in nodes(file) {
        words.extend(edit_span_words(node.span()));
        words.push(u32::from(matches!(node, Node::Element { .. })));
    }
    words
}

fn edit_attr_words(file: &File, attrs: &[Attr]) -> (Vec<u32>, Vec<u8>) {
    let mut rows = vec![];
    let mut names = vec![];
    for attr in attrs {
        rows.extend(edit_span_words(attr.span));
        rows.extend([
            u32::from(attr.written),
            names.len().try_into().unwrap(),
            attr.name.len().try_into().unwrap(),
            file.names.extents.get(&attr.span).map_or(0, |at| at.line),
        ]);
        names.extend(attr.name.as_bytes());
    }
    (rows, names)
}

fn edit_extents(file: &File, attr: &Attr) -> Vec<u32> {
    let mut spans = Vec::new();
    let end = file
        .names
        .extents
        .get(&attr.span)
        .copied()
        .unwrap_or_else(|| attr.value.span());
    let (a, b) = file.names.expression(&attr.value).unwrap_or_default();
    for span in [attr.span, end, a, b] {
        spans.extend(edit_span_words(span));
    }
    spans
}

fn apply_to(
    text: &str,
    mut file: File,
    head: Span,
    test_id: &str,
    property: &str,
    change: StyleChange<&str>,
    compiled: Option<(&Compiled<'_>, &Path)>,
    expectation: Option<(&str, &str)>,
) -> Result<(String, Vec<String>, Span, Range<usize>), Refusal> {
    let target =
        |code, value: &str| Refusal::Target(edit_apply_text(code, test_id, property, value, head));
    let styles = edit_styles(property).ok_or_else(|| {
        let mut bytes = vec![0; property.len() + 128];
        let n = k::ses_edit_argument_error(3, property.as_bytes(), &[], &mut bytes).unwrap();
        bytes.truncate(n.try_into().unwrap());
        Refusal::Type(String::from_utf8(bytes).unwrap())
    })?;
    let token = match change {
        StyleChange::Set(value) => Some(literal(property, &styles, value)?),
        StyleChange::Remove => None,
    };
    let position = edit_span_words(head);
    let node = k::ses_edit_element(&edit_node_words(&file), &position).unwrap();
    if node == 0 {
        return Err(target(1, ""));
    }
    let Some(Node::Element { attrs, .. }) = nodes(&file).nth(usize::try_from(node).unwrap() - 1)
    else {
        unreachable!()
    };
    let (rows, names) = edit_attr_words(&file, attrs);
    let selected = k::ses_edit_property(&rows, &position, &names, property.as_bytes()).unwrap();
    let mut tag = 0;
    let mut spans = Vec::new();
    if selected > 0 {
        let attr = &attrs[selected as usize - 1];
        tag = match attr.value {
            Expr::Number(..) => 1,
            Expr::Str(..) => 4,
            _ => 0,
        };
        spans = edit_extents(&file, attr);
    } else if token.is_some() {
        if let Some(at) = header_end(text, head, (-selected).try_into().unwrap()) {
            spans.extend(edit_span_words(at));
        }
    }
    let mut proof = u32::from(compiled.is_none());
    let mut result = [0; 6];
    let expected = expectation.map_or("", |(_, x)| x);
    let code = loop {
        let reply = k::ses_edit_apply_cut(
            text.as_bytes(),
            expected.as_bytes(),
            &spans,
            selected > 0,
            token.is_some(),
            expectation.is_some(),
            tag,
            proof,
            &mut result,
        )
        .unwrap();
        if reply != 12 {
            break u32::try_from(reply).unwrap();
        }
        let (compiled, path) = compiled.unwrap();
        proof = if compiled.literal(path, head, &attrs[selected as usize - 1], &styles) {
            1
        } else {
            2
        };
    };
    let cut = result[0] as usize..result[1] as usize;
    match code {
        2 => return Err(target(code, &text[cut])),
        3..=6 => return Err(target(code, "")),
        8 => return Err(expectation_refusal(expectation.unwrap().0, text, cut)),
        9..=11 => {}
        _ => unreachable!(),
    }
    let at = Span::at(result[2], result[3], result[4], result[5]);
    let replacement = edit_apply_text(
        code,
        test_id,
        property,
        token.as_deref().unwrap_or_default(),
        head,
    );
    let after = splice(text, cut.clone(), &replacement);
    if !proves_edit(
        text,
        &after,
        &cut,
        &mut file,
        head,
        property,
        token.as_deref(),
    ) {
        return Err(target(7, ""));
    }
    Ok((
        after,
        changed_lines(text, cut.clone(), &replacement),
        at,
        cut,
    ))
}
