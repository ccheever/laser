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

// One projection for each immutable Declared loan in a preview.
// Only handles and the original face tuples cross the boundary.
struct Families<'a> {
    generation: u64,
    book: [u64; 3],
    text: Vec<u8>,
    names: Vec<u64>,
    slots: Vec<u64>,
    exact: Vec<u32>,
    fonts: Vec<&'a DeclaredFont>,
    pairs: Vec<u32>,
}
impl<'a> Families<'a> {
    fn new(generation: u64, declared: &'a Declared) -> Self {
        let n = declared.fonts.len();
        let mut f = Self {
            generation,
            book: [0; 3],
            text: vec![],
            names: vec![0; 8 * n + 4],
            slots: vec![0; 12 * n + 4],
            exact: vec![0; n],
            fonts: vec![],
            pairs: vec![],
        };
        let mut ends = vec![];
        for (name, font) in &declared.fonts {
            f.text.extend(name.as_bytes());
            for &(weight, italic) in &font.faces {
                f.pairs.extend([u32::from(weight), u32::from(italic)]);
            }
            ends.extend([word(f.text.len()), word(f.pairs.len())]);
            f.fonts.push(font);
        }
        f.text.resize(2 * f.text.len(), 0);
        let count = k::cl_rows_catalog(
            generation,
            &ends,
            &f.pairs,
            &mut f.text,
            &mut f.names,
            &mut f.slots,
            &mut f.book,
            &mut f.exact,
        )
        .unwrap();
        assert_eq!(count, word(n) + 1);
        f
    }

    fn lookup(&mut self, name: &str) -> Option<DeclaredFont> {
        self.text.truncate(self.book[2] as usize);
        self.text.extend(name.as_bytes());
        match k::cl_rows_declared(
            self.generation,
            &self.book,
            &self.exact,
            &mut self.text,
            &mut self.names,
            &mut self.slots,
        )
        .unwrap()
        {
            0 | u32::MAX => unreachable!("invalid font snapshot"),
            1 => None,
            n => Some(self.fonts[(n - 2) as usize].clone()),
        }
    }
}

type Catalogs<'a> = std::cell::RefCell<std::collections::HashMap<*const Declared, Families<'a>>>;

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
