use crate::tags::{attrs::Stream, record, validation::diagnostic};
use contract_syntax::{Attr, Span};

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
