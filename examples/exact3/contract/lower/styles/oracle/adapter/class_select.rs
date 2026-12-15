use crate::LowerError;
use contract_syntax::{Attr, Expr, Span};

pub fn names(attrs: &[Attr]) -> Vec<u8> {
    let mut keys = vec![];
    for a in attrs {
        keys.extend(u32::try_from(a.name.len()).unwrap().to_le_bytes());
        keys.extend(a.name.as_bytes());
    }
    keys
}

fn atom(value: &Expr) -> (u8, &str) {
    match value {
        Expr::Ident(name, _) => (1, name),
        Expr::Ternary(..) => (2, ""),
        _ => (0, ""),
    }
}

pub fn input(c: &Attr) -> ([u8; 3], &str, &str, [Span; 3]) {
    let (kind, key) = atom(&c.value);
    if let Expr::Ternary(_, yes, no, _) = &c.value {
        let (a, left) = atom(yes);
        let (b, right) = atom(no);
        ([kind, a, b], left, right, [c.span, yes.span(), no.span()])
    } else {
        ([kind, 0, 0], key, "", [c.span; 3])
    }
}

pub fn find(keys: &[u8], name: &str) -> Option<usize> {
    let code = cl_ffi::cl_styles_class_find(keys, name.as_bytes()).unwrap();
    crate::tags::record("class_find");
    match code {
        0 => None,
        u32::MAX => panic!("bad attribute stream"),
        n => Some((n - 1) as usize),
    }
}

pub fn select<'s>(
    c: &Attr,
    style: &dyn Fn(&str) -> Option<&'s [Attr]>,
) -> Result<(String, &'s [Attr], Option<&'s [Attr]>), LowerError> {
    let (kinds, left, right, at) = input(c);
    let mut dst = vec![0; 160 + 2 * (left.len() + right.len())];
    let mut reply = 0;
    let mut first = None;
    let mut second = None;
    loop {
        let code = cl_ffi::cl_styles_class_select(
            &kinds,
            left.as_bytes(),
            right.as_bytes(),
            reply,
            &mut dst,
        )
        .unwrap();
        crate::tags::record("class_select");
        let text = || std::str::from_utf8(&dst[..code as u32 as usize]).unwrap();
        match code >> 32 {
            1 => {
                first = style(left);
                reply = if first.is_some() { 2 } else { 1 };
            }
            2 => {
                second = style(right);
                reply = if second.is_some() { 4 } else { 3 };
            }
            3 => return Ok((text().into(), first.unwrap(), None)),
            4 => return Ok((text().into(), first.unwrap(), Some(second.unwrap()))),
            op @ 5..=7 => {
                let (id, message) = text().split_once('\0').unwrap();
                let id = match id {
                    "lower-class-name" => "lower-class-name",
                    "lower-unknown-class" => "lower-unknown-class",
                    _ => panic!("invalid class diagnostic"),
                };
                return Err(LowerError {
                    id,
                    message: message.into(),
                    span: at[(op - 5) as usize],
                });
            }
            _ => panic!("bad class request"),
        }
    }
}
