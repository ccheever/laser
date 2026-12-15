use crate::{LowerError, StyleId, Ty};
use contract_syntax::{Attr, Expr, Span};

fn decision(code: u64, dst: &[u8], span: Span) -> Result<(u32, u32), LowerError> {
    assert_ne!(code, u64::MAX);
    let response = (code >> 32) as u32;
    if response == 5 {
        let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
            .unwrap()
            .split_once('\0')
            .unwrap();
        let id = match id {
            "lower-decoration-style" => "lower-decoration-style",
            "lower-decoration-duplicate" => "lower-decoration-duplicate",
            _ => panic!("unexpected decoration diagnostic"),
        };
        return Err(LowerError {
            id,
            message: message.into(),
            span,
        });
    }
    Ok((response, code as u32))
}

pub fn expand(style: &str, attr: &Attr, rows: &mut Vec<u8>) -> Result<(StyleId, Expr, Ty), LowerError> {
    let mut value = attr.value.clone();
    let mut state = [u32::try_from(rows.len()).unwrap(), 0];
    let mut dst = vec![0; style.len() + attr.name.len() + 256];
    loop {
        let (kind, text, bits) = match &value {
            Expr::Str(text, _) => (1, text.as_str(), 0),
            Expr::Number(number, _) => (2, "", number.to_bits()),
            _ => (0, "", 0),
        };
        rows.resize(state[0] as usize + text.len() + 10, 0);
        let code = cl_ffi::cl_styles_paint_append(
            style.as_bytes(),
            attr.name.as_bytes(),
            text.as_bytes(),
            kind,
            bits,
            &mut state,
            rows,
            &mut dst,
        ).unwrap();
        crate::tags::record("decoration_append");
        let (op, row) = decision(code, &dst, attr.span)?;
        let ty = match op {
            1 => Ty::String,
            2 => Ty::Number,
            3 => {
                value = crate::shorthands::component(&value, &attr.name, row as usize)?;
                continue;
            }
            _ => panic!("unexpected decoration response"),
        };
        rows.truncate(state[0] as usize);
        return Ok((StyleId::ALL[row as usize], value, ty));
    }
}

pub fn publish(style: &str, phase: u32, span: Span) -> Result<(), LowerError> {
    let mut dst = vec![0; style.len() + 256];
    let code = cl_ffi::cl_styles_paint(style.as_bytes(), b"", phase, &mut dst).unwrap();
    crate::tags::record("decoration_paint");
    assert_eq!(decision(code, &dst, span)?, (4, 0));
    Ok(())
}
