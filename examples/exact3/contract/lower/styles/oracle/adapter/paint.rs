use crate::{LowerError, StyleId, Ty};
use contract_syntax::{Attr, Expr, Span};

fn request(style: &str, name: &str, kind: u32, span: Span) -> Result<(u32, u32), LowerError> {
    let mut dst = vec![0; style.len() + name.len() + 256];
    let code = cl_ffi::cl_styles_paint(style.as_bytes(), name.as_bytes(), kind, &mut dst).unwrap();
    crate::tags::record("decoration_paint");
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

pub fn expand(style: &str, attr: &Attr) -> Result<(StyleId, Expr, Ty), LowerError> {
    let mut value = attr.value.clone();
    let mut phase = 0;
    loop {
        let kind = match value {
            Expr::Str(..) => 1,
            Expr::Number(..) => 2,
            _ => 0,
        };
        let (op, row) = request(style, &attr.name, phase + kind, attr.span)?;
        let ty = match op {
            1 => Ty::String,
            2 => Ty::Number,
            3 if phase == 0 => {
                value = crate::shorthands::component(&value, &attr.name, row as usize)?;
                phase = 3;
                continue;
            }
            _ => panic!("unexpected decoration response"),
        };
        return Ok((StyleId::ALL[row as usize], value, ty));
    }
}

pub fn publish(style: &str, replaced: bool, span: Span) -> Result<(), LowerError> {
    assert_eq!(request(style, "", 6 + u32::from(replaced), span)?, (4, 0));
    Ok(())
}
