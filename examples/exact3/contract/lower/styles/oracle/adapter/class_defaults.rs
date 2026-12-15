use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;

pub(crate) fn ids(a: &Attr) -> Vec<u8> {
    crate::anatomy::rows_of(a)
        .into_iter()
        .map(|id| id as u8)
        .collect()
}

pub(crate) fn pool(both: &[&Attr]) -> Vec<u8> {
    let mut dst = Vec::new();
    for a in both {
        for bytes in [a.name.as_bytes(), ids(a).as_slice()] {
            dst.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
            dst.extend(bytes);
        }
    }
    dst
}

pub(crate) fn absent(a: &Attr, unwritten: &[(StyleId, Expr)], span: Span) -> Option<Expr> {
    let defaults: Vec<_> = unwritten.iter().map(|(id, _)| *id as u8).collect();
    let rows = ids(a);
    let mut state = [0; 2];
    let mut reply = 0;
    loop {
        let code =
            cl_ffi::cl_styles_class_absent(a.name.as_bytes(), &rows, &defaults, reply, &mut state)
                .unwrap();
        crate::tags::record("class_absent");
        let index = code as u32 as usize;
        match code >> 32 {
            0 => return None,
            1 => return Some(Expr::None(span)),
            2 => return Some(unwritten[index].1.clone()),
            3 => {
                reply = if unwritten[index].1 == unwritten[state[1] as usize].1 {
                    1
                } else {
                    2
                }
            }
            _ => panic!("invalid class defaults request"),
        }
    }
}
