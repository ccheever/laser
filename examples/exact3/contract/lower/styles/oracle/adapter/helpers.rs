use crate::tags::{attrs::Stream, record, validation::diagnostic};
use contract_syntax::{Attr, Expr, Span, TemplatePart};

pub(crate) fn field(tag: &str, attrs: &[Attr], atom: bool) -> Result<(), crate::LowerError> {
    let stream = Stream::attrs(attrs);
    let mut dst = vec![0; 384];
    let code = if atom {
        record("atom_field");
        cl_ffi::cl_styles_atoms_check_field(tag.as_bytes(), &stream.data, &mut dst)
    } else {
        record("decoration_field");
        cl_ffi::cl_styles_decorations_check_field(tag.as_bytes(), &stream.data, &mut dst)
    }
    .unwrap();
    diagnostic(code, dst, &stream, attrs, Span::default())
}

pub(crate) fn words(text: &str, atom: bool) -> Vec<&str> {
    let mut bounds = vec![0; text.len() + 2];
    let n = cl_ffi::cl_styles_words(text.as_bytes(), atom, &mut bounds).unwrap();
    record(if atom {
        "atom_words"
    } else {
        "shorthand_words"
    });
    bounds[..2 * n as usize]
        .chunks_exact(2)
        .map(|range| &text[range[0] as usize..range[1] as usize])
        .collect()
}

pub(crate) fn axes(attrs: &[Attr]) -> bool {
    let stream = Stream::attrs(attrs);
    let result = cl_ffi::cl_styles_default_axes(&stream.data).unwrap();
    record("default_axes");
    assert!(result <= 1);
    result != 0
}

pub(crate) fn refusal(state: &str, row: &Attr, values: bool) -> Option<crate::LowerError> {
    let stream = Stream::attrs(std::slice::from_ref(row));
    let mut bytes = vec![0; 512 + state.len() * 2 + row.name.len() + stream.data.len()];
    let code =
        cl_ffi::cl_styles_refusal(state.as_bytes(), &stream.data, values, &mut bytes).unwrap();
    record("state_refusal");
    if code == 0 {
        return None;
    }
    let span = match code >> 32 {
        1 => row.span,
        2 => row.value.span(),
        _ => panic!("invalid diagnostic span"),
    };
    let (id, message) = std::str::from_utf8(&bytes[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    let id = ["lower-state-row", "lower-state-literal", "lower-attr-value"]
        .into_iter()
        .find(|&s| s == id)
        .unwrap();
    Some(crate::LowerError {
        id,
        message: message.into(),
        span,
    })
}

pub(crate) fn text(mut bytes: Vec<u8>, count: u32) -> String {
    assert!((count as usize) <= bytes.len());
    bytes.truncate(count as usize);
    String::from_utf8(bytes).unwrap()
}

pub(crate) fn sides_literal(
    name: &str,
    text: &str,
    span: Span,
) -> Result<Option<Vec<contract_syntax::Expr>>, crate::LowerError> {
    use contract_syntax::Expr;
    let mut rows = [0; 8];
    let mut dst = vec![0; name.len() + text.len() + 256];
    let code = cl_ffi::cl_styles_sides_literal(
        name.as_bytes(),
        text.as_bytes(),
        false,
        &mut rows,
        &mut dst,
    )
    .unwrap();
    record("sides_literal");
    if code == 0 {
        return Ok(None);
    }
    if code >> 32 == 1 {
        let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
            .unwrap()
            .split_once('\0')
            .unwrap();
        let id = ["lower-attr-value", "lower-css-shorthand"]
            .into_iter()
            .find(|&key| key == id)
            .unwrap();
        return Err(crate::LowerError {
            id,
            message: message.into(),
            span,
        });
    }
    assert!(matches!(code, 2 | 4));
    Ok(Some(
        rows[..2 * code as usize]
            .chunks_exact(2)
            .map(|row| match row[0] {
                1 => Expr::Str(
                    text[(row[1] >> 32) as usize..row[1] as u32 as usize].into(),
                    span,
                ),
                2 => Expr::Number(f64::from_bits(row[1]), span),
                _ => unreachable!(),
            })
            .collect(),
    ))
}

fn template_input(parts: &[TemplatePart]) -> (Vec<u8>, Vec<&Expr>) {
    let mut data = Vec::new();
    let mut refs = Vec::new();
    for part in parts {
        let (kind, text) = match part {
            TemplatePart::Text(s) => (0, s.as_str()),
            TemplatePart::Expr(e) => {
                refs.push(e);
                match e {
                    Expr::Str(s, _) => (1, s.as_str()),
                    Expr::Number(..) => (2, ""),
                    _ => (3, ""),
                }
            }
        };
        data.push(kind);
        data.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        data.extend(text.as_bytes());
    }
    (data, refs)
}

pub(crate) fn template_words(
    parts: &[contract_syntax::TemplatePart],
    span: Span,
) -> Option<Vec<contract_syntax::Expr>> {
    use contract_syntax::{Expr, TemplatePart};
    let (data, refs) = template_input(parts);
    let mut flat = vec![0; data.len()];
    let mut dst = vec![0; data.len() * 8];
    let code = cl_ffi::cl_styles_template_words(&data, &mut flat, &mut dst).unwrap();
    record("template_words");
    assert_ne!(code, u64::MAX);
    if code == 0 {
        return None;
    }
    let mut input = &dst[..code as u32 as usize];
    let mut words = Vec::new();
    while let Some((&kind, rest)) = input.split_first() {
        input = rest;
        let mut pieces = read_parts(&mut input, &refs);
        words.push(match kind {
            1 => {
                let TemplatePart::Text(s) = pieces.pop().unwrap() else {
                    unreachable!()
                };
                assert!(pieces.is_empty());
                Expr::Str(s, span)
            }
            3 => Expr::Template(pieces, span),
            _ => unreachable!(),
        });
    }
    assert_eq!(words.len() + 1, (code >> 32) as usize);
    Some(words)
}

fn read_parts(cursor: &mut &[u8], refs: &[&Expr]) -> Vec<TemplatePart> {
    let mut input = *cursor;
    let mut pieces = Vec::new();
    while input[0] != 0 {
        let tag = input[0];
        let value = u32::from_le_bytes(input[1..5].try_into().unwrap()) as usize;
        input = &input[5..];
        pieces.push(match tag {
            1 => {
                let (text, rest) = input.split_at(value);
                input = rest;
                TemplatePart::Text(std::str::from_utf8(text).unwrap().into())
            }
            2 => TemplatePart::Expr(refs[value].clone()),
            _ => unreachable!(),
        });
    }
    input = &input[1..];
    *cursor = input;
    pieces
}

#[derive(Default)]
struct ResultTree {
    bytes: Vec<u8>,
    spans: Vec<(usize, Span)>,
}

impl ResultTree {
    fn push(&mut self, e: &Expr) {
        let (kind, payload) = match e {
            Expr::Str(s, _) => (1, s.as_bytes().to_vec()),
            Expr::Template(parts, _) => (2, template_input(parts).0),
            Expr::Ternary(..) | Expr::Match { .. } => (3, vec![]),
            Expr::Let { .. } => (4, vec![]),
            _ => (0, vec![]),
        };
        self.spans.push((self.bytes.len() + 1, e.span()));
        self.bytes.push(kind);
        self.bytes
            .extend(u32::try_from(payload.len()).unwrap().to_le_bytes());
        self.bytes.extend(payload);
        match e {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => {
                self.push(a);
                self.push(b);
            }
            Expr::Let { body, .. } => self.push(body),
            _ => {}
        }
    }
}

fn read_rows(e: &Expr, width: usize, cursor: &mut &[u8]) -> Vec<Expr> {
    if cursor[0] == 5 {
        *cursor = &cursor[1..];
        return match e {
            Expr::Ternary(c, a, b, at) => {
                let left = read_rows(a, width, cursor);
                let right = read_rows(b, width, cursor);
                left.into_iter()
                    .zip(right)
                    .map(|(a, b)| Expr::Ternary(c.clone(), Box::new(a), Box::new(b), *at))
                    .collect()
            }
            Expr::Match {
                subject,
                var,
                some,
                none,
                span,
            } => {
                let left = read_rows(some, width, cursor);
                let right = read_rows(none, width, cursor);
                left.into_iter()
                    .zip(right)
                    .map(|(a, b)| Expr::Match {
                        subject: subject.clone(),
                        var: var.clone(),
                        some: Box::new(a),
                        none: Box::new(b),
                        span: *span,
                    })
                    .collect()
            }
            Expr::Let {
                name,
                value,
                body,
                span,
            } => read_rows(body, width, cursor)
                .into_iter()
                .map(|b| Expr::Let {
                    name: name.clone(),
                    value: value.clone(),
                    body: Box::new(b),
                    span: *span,
                })
                .collect(),
            _ => unreachable!(),
        };
    }
    let refs: Vec<_> = match e {
        Expr::Template(parts, _) => parts
            .iter()
            .filter_map(|p| match p {
                TemplatePart::Expr(x) => Some(x),
                _ => None,
            })
            .collect(),
        _ => vec![],
    };
    let mut out = Vec::with_capacity(width);
    for _ in 0..width {
        let kind = cursor[0];
        *cursor = &cursor[1..];
        out.push(match kind {
            0 => e.clone(),
            1 => {
                let n = u32::from_le_bytes(cursor[..4].try_into().unwrap()) as usize;
                let text = std::str::from_utf8(&cursor[4..4 + n]).unwrap();
                *cursor = &cursor[4 + n..];
                Expr::Str(text.into(), e.span())
            }
            2 => {
                let n = f64::from_le_bytes(cursor[..8].try_into().unwrap());
                *cursor = &cursor[8..];
                Expr::Number(n, e.span())
            }
            3 => Expr::Template(read_parts(cursor, &refs), e.span()),
            _ => unreachable!(),
        });
    }
    out
}

pub(crate) fn sides(name: &str, value: &Expr) -> Result<Option<Vec<Expr>>, crate::LowerError> {
    if let Expr::Str(s, span) = value {
        return sides_literal(name, s, *span);
    }
    let mut tree = ResultTree::default();
    tree.push(value);
    let mut flat = vec![0; 2 * tree.bytes.len()];
    let mut words = vec![0; 8 * tree.bytes.len()];
    let mut dst = vec![0; 256 + name.len() + 12 * tree.bytes.len()];
    let code = cl_ffi::cl_styles_sides(
        name.as_bytes(),
        &tree.bytes,
        &mut flat,
        &mut words,
        &mut dst,
    )
    .unwrap();
    record("sides");
    assert_ne!(code, u64::MAX);
    if code == 0 {
        return Ok(None);
    }
    let high = (code >> 32) as usize;
    let mut data = &dst[..code as u32 as usize];
    if matches!(high, 2 | 4) {
        let rows = read_rows(value, high, &mut data);
        assert!(data.is_empty());
        return Ok(Some(rows));
    }
    let span = tree
        .spans
        .into_iter()
        .find(|(offset, _)| *offset == high)
        .unwrap()
        .1;
    let (id, message) = std::str::from_utf8(data).unwrap().split_once('\0').unwrap();
    let id = ["lower-css-shorthand", "lower-attr-value"]
        .into_iter()
        .find(|&s| s == id)
        .unwrap();
    Err(crate::LowerError {
        id,
        message: message.into(),
        span,
    })
}

pub(crate) fn computed_list<'a>(
    name: &str,
    value: &'a Expr,
    body: &dyn Fn(&str) -> Option<&'a Expr>,
) -> Result<(), crate::LowerError> {
    let graph = crate::lower_computed_k::Graph::build(value, body);
    let mut stack = vec![0; 18 * graph.spans.len() + 1];
    let mut flat = vec![0; graph.nodes.len().max(128 + 4 * name.len())];
    let mut words = vec![0; 8 * graph.nodes.len()];
    let mut dst = vec![0; 384 + 6 * name.len()];
    let code = cl_ffi::cl_styles_computed_list(
        name.as_bytes(),
        &graph.nodes,
        &mut stack,
        &mut flat,
        &mut words,
        &mut dst,
    )
    .unwrap();
    assert_ne!(code, u64::MAX);
    record("computed_list");
    if code == 0 {
        return Ok(());
    }
    let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    assert_eq!(id, "lower-css-shorthand");
    Err(crate::LowerError {
        id: "lower-css-shorthand",
        message: message.into(),
        span: graph.spans[(code >> 32) as usize - 1],
    })
}

pub(crate) fn literals(e: &Expr) -> Option<Vec<(&str, Span)>> {
    let rows = crate::lower_choice_k::Choices::from_expr(e);
    let mut indices = vec![0; rows.nodes.len()];
    let code = cl_ffi::cl_styles_literals(&rows.kinds, &mut indices).unwrap();
    assert_ne!(code, u64::MAX);
    record("literals");
    if code == 0 {
        return None;
    }
    Some(
        indices[..code as usize - 1]
            .iter()
            .map(|&i| match rows.nodes[i as usize] {
                Expr::Str(text, at) => (text.as_str(), *at),
                _ => unreachable!(),
            })
            .collect(),
    )
}

pub(crate) fn portable_literal(value: &Expr, name: &str) -> Result<(), crate::LowerError> {
    let rows = crate::lower_choice_k::Choices::from_expr(value);
    let mut dst = vec![0; 192 + name.len()];
    let code = cl_ffi::cl_styles_portable_literal(&rows.kinds, name.as_bytes(), &mut dst).unwrap();
    assert_ne!(code, u64::MAX);
    record("portable_literal");
    if code == 0 {
        return Ok(());
    }
    let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    assert_eq!(id, "lower-css-interaction");
    Err(crate::LowerError {
        id: "lower-css-interaction",
        message: message.into(),
        span: rows.nodes[(code >> 32) as usize - 1].span(),
    })
}

pub(crate) fn text_box(
    name: &str,
    text: &str,
    span: Span,
) -> Result<[String; 2], crate::LowerError> {
    let mut lower = vec![0; text.len()];
    let mut offsets = vec![0; text.len() + 2];
    let mut dst = vec![0; text.len() + name.len() + 192];
    let code = cl_ffi::cl_styles_text_box(
        name.as_bytes(),
        text.as_bytes(),
        &mut offsets,
        &mut lower,
        &mut dst,
    )
    .unwrap();
    assert_ne!(code, u64::MAX);
    record("text_box");
    let (a, b) = std::str::from_utf8(&dst[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    if code >> 32 == 0 {
        return Ok([a.into(), b.into()]);
    }
    assert_eq!(a, "lower-css-shorthand");
    Err(crate::LowerError {
        id: "lower-css-shorthand",
        message: b.into(),
        span,
    })
}

pub(crate) fn timeline(
    name: &str,
    text: &str,
    span: Span,
) -> Result<Vec<String>, crate::LowerError> {
    let mut offsets = vec![0; text.len() + 2];
    let mut dst = vec![0; text.len() + name.len() + 192];
    let code = cl_ffi::cl_styles_timeline(name.as_bytes(), text.as_bytes(), &mut offsets, &mut dst)
        .unwrap();
    assert_ne!(code, u64::MAX);
    record("timeline");
    dst.truncate(code as u32 as usize);
    if code >> 32 != 0 {
        let (id, message) = std::str::from_utf8(&dst).unwrap().split_once('\0').unwrap();
        assert_eq!(id, "lower-css-shorthand");
        return Err(crate::LowerError {
            id: "lower-css-shorthand",
            message: message.into(),
            span,
        });
    }
    let n = 4 + u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
    let m = n + 1 + dst[n] as usize;
    let mut out = vec![
        std::str::from_utf8(&dst[4..n]).unwrap().into(),
        std::str::from_utf8(&dst[n+1..m]).unwrap().into(),
    ];
    if m < dst.len() {
        out.push(std::str::from_utf8(&dst[m..]).unwrap().into());
    }
    Ok(out)
}

pub(crate) fn check_text_box(
    tag: &str,
    parent_tag: Option<&str>,
    attrs: &[Attr],
) -> Result<(), crate::LowerError> {
    let (data, sites) = crate::lower_choice_k::attributes(attrs);
    let mut offsets = vec![0; data.len() + 2];
    let mut lower = vec![0; data.len()];
    let mut dst = vec![0; 256 + data.len()];
    let code = cl_ffi::cl_styles_check_text_box(
        tag.as_bytes(),
        parent_tag.unwrap_or_default().as_bytes(),
        &data,
        &mut offsets,
        &mut lower,
        &mut dst,
    )
    .unwrap();
    assert_ne!(code, u64::MAX);
    record("check_text_box");
    if code == 0 {
        return Ok(());
    }
    let i = sites.binary_search(&((code >> 32) as u32)).unwrap();
    let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    assert_eq!(id, "lower-attr-tag");
    Err(crate::LowerError {
        id: "lower-attr-tag",
        message: message.into(),
        span: attrs[i].span,
    })
}

fn column_rows(
    name: &str,
    text: &str,
    span: Span,
    pair: bool,
) -> Result<Vec<Expr>, crate::LowerError> {
    let mut dst = vec![0; text.len() + 192];
    let code = if pair {
        let mut offsets = vec![0; text.len() + 2];
        cl_ffi::cl_styles_columns(text.as_bytes(), &mut offsets, &mut dst)
    } else {
        cl_ffi::cl_styles_columns_longhand(name.as_bytes(), text.as_bytes(), &mut dst)
    }
    .unwrap();
    assert_ne!(code, u64::MAX);
    record(if pair { "columns" } else { "columns_longhand" });
    let mut data = &dst[..code as u32 as usize];
    if code >> 32 != 0 {
        let (id, message) = std::str::from_utf8(data).unwrap().split_once('\0').unwrap();
        let id = ["lower-css-shorthand", "lower-attr-value"]
            .into_iter()
            .find(|&s| s == id)
            .unwrap();
        return Err(crate::LowerError {
            id,
            message: message.into(),
            span,
        });
    }
    let mut rows = vec![];
    while !data.is_empty() {
        let tag = data[0];
        data = &data[1..];
        match tag {
            1 => {
                let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
                rows.push(Expr::Str(
                    std::str::from_utf8(&data[4..4 + n]).unwrap().into(),
                    span,
                ));
                data = &data[4 + n..];
            }
            2 => {
                rows.push(Expr::Number(
                    f64::from_le_bytes(data[..8].try_into().unwrap()),
                    span,
                ));
                data = &data[8..];
            }
            _ => unreachable!(),
        }
    }
    Ok(rows)
}

pub(crate) fn columns(text: &str, span: Span) -> Result<[Expr; 2], crate::LowerError> {
    Ok(column_rows("columns", text, span, true)?.try_into().unwrap())
}

pub(crate) fn columns_longhand(
    name: &str,
    text: &str,
    span: Span,
) -> Result<Expr, crate::LowerError> {
    let [row]: [Expr; 1] = column_rows(name, text, span, false)?.try_into().unwrap();
    Ok(row)
}

pub(crate) fn font(text: &str, span: Span) -> Result<[Expr; 2], crate::LowerError> {
    let mut dst = vec![0; 512];
    let code = cl_ffi::cl_styles_font(text.as_bytes(), &mut dst).unwrap();
    assert_ne!(code, u64::MAX);
    record("font");
    let (a, b) = std::str::from_utf8(&dst[..code as u32 as usize])
        .unwrap()
        .split_once('\0')
        .unwrap();
    if code >> 32 == 0 {
        return Ok([Expr::Str(a.into(), span), Expr::Str(b.into(), span)]);
    }
    assert_eq!(a, "lower-css-shorthand");
    Err(crate::LowerError {
        id: "lower-css-shorthand",
        message: b.into(),
        span,
    })
}

pub(crate) fn font_clear(text: &str) -> Option<&'static str> {
    let index = cl_ffi::cl_styles_font_clear(text.as_bytes()).unwrap();
    record("font_clear");
    [None, Some("inherit"), Some("unset")][index as usize]
}

pub(crate) fn decoration(text: &str, span: Span) -> Result<String, crate::LowerError> {
    let mut dst = vec![0; text.len() * 3 + 256];
    let mut offsets = vec![0; text.len() + 2];
    let code = cl_ffi::cl_styles_decoration(text.as_bytes(), &mut offsets, &mut dst).unwrap();
    assert_ne!(code, u64::MAX);
    record("decoration");
    dst.truncate(code as u32 as usize);
    let value = String::from_utf8(dst).unwrap();
    if code >> 32 == 0 {
        return Ok(value);
    }
    let (id, message) = value.split_once('\0').unwrap();
    assert_eq!(id, "lower-css-shorthand");
    Err(crate::LowerError {
        id: "lower-css-shorthand",
        message: message.into(),
        span,
    })
}

pub(crate) fn state_choices(e: &Expr) -> u32 {
    let choices = crate::lower_choice_k::Choices::from_expr(e);
    let code = cl_ffi::cl_styles_state_choices(&choices.kinds, &choices.strings()).unwrap();
    assert!(code <= 3);
    record("state_choices");
    code
}

pub(crate) fn vertical_align(text: &str, span: Span) -> Result<[Expr; 2], crate::LowerError> {
    use exact_kernel_style::{StyleId, StyleProps, StyleValue};
    let mut dst = vec![0; text.len() + 256];
    let mut reply = 0;
    loop {
        let code = cl_ffi::cl_styles_vertical(text.as_bytes(), reply, &mut dst).unwrap();
        assert_ne!(code, u64::MAX);
        record("vertical_align");
        let bytes = &dst[..code as u32 as usize];
        match code >> 32 {
            3 => {
                assert_eq!(reply, 0);
                let word = std::str::from_utf8(bytes).unwrap();
                let mut probe = StyleProps::default();
                reply = match probe.set_dynamic(StyleId::BaselineShift, &StyleValue::Text(word.into())) {
                    Ok(()) => 1,
                    Err(_) => 2,
                };
            }
            1 => {
                let (id, message) = std::str::from_utf8(bytes).unwrap().split_once('\0').unwrap();
                assert_eq!(id, "lower-css-shorthand");
                return Err(crate::LowerError {
                    id: "lower-css-shorthand",
                    message: message.into(),
                    span,
                });
            }
            0 | 2 => {
                let end = bytes.iter().position(|b| *b == 0).unwrap();
                let align = Expr::Str(std::str::from_utf8(&bytes[..end]).unwrap().into(), span);
                let data = &bytes[end + 1..];
                let shift = if code >> 32 == 0 {
                    Expr::Number(f64::from_le_bytes(data.try_into().unwrap()), span)
                } else {
                    Expr::Str(std::str::from_utf8(data).unwrap().into(), span)
                };
                return Ok([align, shift]);
            }
            _ => panic!("invalid alignment reply"),
        }
    }
}
