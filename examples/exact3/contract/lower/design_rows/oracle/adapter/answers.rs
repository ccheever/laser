fn measure(cx: &LowerCx, name: &str) -> Option<(forma::Kind, Vec<String>)> {
    let mut keys = Tape::default();
    let mut css = Tape::default();
    let mut values = vec![];
    let mut input = vec![];
    for (n, kind, list) in &cx.measures {
        keys.text(n);
        for value in list {
            css.text(value);
            css.finish();
            values.push(value);
        }
        input.extend([keys.finish(), *kind as u32, word(values.len())]);
    }
    keys.text(name.trim());
    let last = keys.finish();
    let ids = keys.ids();
    for r in input.chunks_exact_mut(3) {
        r[0] = ids[r[0] as usize];
    }
    let mut dst = vec![0; 1 + values.len()];
    let n = k::cl_rows_measure(&input, &css.ids(), ids[last as usize], &mut dst).unwrap();
    assert!(n > 0 && n != u32::MAX);
    if dst[0] == 0 {
        return crate::scale::values(cx, name).map(|v| (forma::Kind::Length, v));
    }
    let kind = cx.measures[(dst[0] - 1) as usize].1;
    let list = dst[1..n as usize]
        .iter()
        .map(|&i| values[i as usize].clone())
        .collect::<Vec<_>>();
    Some((kind, crate::scale::expanded(kind, &list)))
}

fn declared(fonts: &BTreeMap<String, DeclaredFont>, name: &str) -> Option<DeclaredFont> {
    let mut keys = Tape::default();
    let mut pairs = vec![];
    let mut input = vec![];
    for (n, f) in fonts {
        keys.text(n);
        let id = keys.finish();
        keys.text(&n.to_ascii_lowercase());
        for &(w, it) in &f.faces {
            pairs.extend([u32::from(w), u32::from(it)]);
        }
        input.extend([id, keys.finish(), word(pairs.len())]);
    }
    keys.text(&name.to_ascii_lowercase());
    let last = keys.finish();
    let ids = keys.ids();
    for r in input.chunks_exact_mut(3) {
        for id in &mut r[..2] {
            *id = ids[*id as usize];
        }
    }
    match k::cl_rows_declared(&input, &pairs, ids[last as usize]).unwrap() {
        0 | u32::MAX => unreachable!(),
        1 => None,
        n => Some(fonts.values().nth((n - 2) as usize).unwrap().clone()),
    }
}

fn style_value(
    cx: &LowerCx,
    a: &Attr,
    rows: &[exact_kernel_style::StyleId],
    ty: &Ty,
    fonts: &[crate::FontUse],
    scope: &contract_types::Scope,
    shapes: &contract_types::Shapes,
) -> Result<(), LowerError> {
    let ids = rows.iter().map(|id| *id as u8).collect::<Vec<_>>();
    let kinds = syntax(&a.value)
        .1
        .into_iter()
        .map(|e| match e {
            Expr::None(_) => 0,
            Expr::Str(..) => 1,
            Expr::Bool(b, _) => 2 + u8::from(*b),
            Expr::Number(..) => 4,
            Expr::Ternary(..) => 7,
            Expr::Match { .. } => 8,
            Expr::Let { .. } => 9,
            Expr::Template(..) => 11,
            _ => 6,
        })
        .collect::<Vec<_>>();
    let text = match &a.value {
        Expr::Str(s, _) => s.as_bytes(),
        _ => &[],
    };
    let mut bytes = [0; 512];
    let result = k::cl_rows_style(
        a.name.as_bytes(),
        &ids,
        &kinds,
        text,
        ty.is_string(),
        &mut vec![0; kinds.len()],
        &mut bytes,
    )
    .unwrap();
    match result >> 32 {
        1 => Ok(()),
        2 => Err(LowerError {
            id: "lower-attr-value",
            message: String::from_utf8(bytes[..low_word(result) as usize].to_vec()).unwrap(),
            span: a.span,
        }),
        11 => crate::theme::mode_pins(cx, a),
        // The public values provider bundles measure expansion, private
        // style_value and token_error behind this single callback.
        12 => crate::values::check_style_value(cx, a, rows, ty, fonts, scope, shapes),
        _ => unreachable!(),
    }
}

fn messages(
    rows: &[Row],
    errors: Vec<Option<LowerError>>,
    places: &[u32],
    spans: &[Span],
    coords: &[u32],
    selected: &[u32],
) -> Vec<Broken> {
    let mut offsets = vec![];
    let mut text = vec![];
    let mut ids = vec![];
    for e in errors {
        let start = word(text.len());
        let Some(e) = e else {
            offsets.extend([start; 3]);
            ids.push("");
            continue;
        };
        ids.push(e.id);
        text.extend_from_slice(e.id.as_bytes());
        let mid = word(text.len());
        text.extend_from_slice(e.message.as_bytes());
        offsets.extend([start, mid, word(text.len())]);
    }
    let count = selected.len() / 2;
    let mut words = vec![0; count * 9];
    let mut origins = vec![0; count];
    let size = selected
        .chunks_exact(2)
        .map(|p| {
            let at = places[7 * p[0] as usize] as usize * 3;
            (offsets[at + 2] - offsets[at]) as usize
        })
        .sum();
    let mut bytes = vec![0; size];
    let n = k::cl_rows_messages(
        selected,
        places,
        coords,
        &offsets,
        &text,
        &mut origins,
        &mut words,
        &mut bytes,
    )
    .unwrap();
    assert_eq!(n, word(count));
    origins
        .into_iter()
        .zip(words.chunks_exact(9))
        .map(|(origin, d)| {
            let at = origin as usize * 7;
            let r = places[at] as usize;
            let row = Attr {
                span: spans[places[at + 1] as usize],
                ..rows[r].attr.clone()
            };
            let id = ids[r];
            assert_eq!(id.as_bytes(), &bytes[d[0] as usize..d[1] as usize]);
            let span = spans[d[8] as usize];
            assert_eq!([span.source_id, span.line, span.col, span.end_col], d[4..8]);
            let message = String::from_utf8(bytes[d[2] as usize..d[3] as usize].to_vec()).unwrap();
            Broken {
                row,
                error: LowerError { id, message, span },
            }
        })
        .collect()
}
