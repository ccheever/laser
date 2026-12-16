use crate::tags::{self, AttrTarget};
use contract_syntax::{Attr, Expr, state::state_of};

pub(crate) fn inputs(a: &Attr) -> (u32, bool, Vec<u8>) {
    let name = state_of(&a.name).map_or(a.name.as_str(), |(_, row)| row);
    let (kind, four) = match tags::attr_valued(name, &a.value) {
        Some(AttrTarget::Styles(rows)) => (0, four_sided(rows)),
        Some(AttrTarget::Flex) => (4, false),
        Some(AttrTarget::Shorthand) => (5, false),
        _ => (u32::MAX, false),
    };
    let mut pending = vec![&a.value];
    let mut kinds = vec![];
    while let Some(expr) = pending.pop() {
        kinds.push(match expr {
            Expr::Str(..) => 1,
            Expr::Number(..) => 2,
            Expr::None(_) => 3,
            Expr::Ternary(_, yes, no, _) => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                4
            }
            _ => 0,
        })
    }
    (kind, four, kinds)
}

pub(crate) fn longhands(a: &Attr) -> Option<Vec<Attr>> {
    let (kind, four, kinds) = inputs(a);
    let rows = crate::lower_class_k::ids(a);
    let name = state_of(&a.name).map_or(a.name.as_str(), |(_, row)| row);
    let mut values = vec![];
    let mut reply = 0;
    loop {
        let code = cl_ffi::cl_styles_class_project(
            a.name.as_bytes(),
            &rows,
            &kinds,
            kind,
            four,
            reply,
            u32::try_from(values.len()).unwrap(),
        )
        .unwrap();
        crate::tags::record("class_projection");
        let index = code as u32 as usize;
        reply = match code >> 32 {
            0 => return None,
            1 => match crate::shorthands::sides(name, &a.value) {
                Ok(Some(projected)) => {
                    values = projected;
                    2
                }
                Ok(None) => 1,
                Err(_) => 3,
            },
            op @ (2 | 3) => {
                let value = if op == 2 {
                    crate::shorthands::component(&a.value, name, index)
                } else {
                    crate::values::flex_component(&a.value, index)
                };
                match value {
                    Ok(v) => {
                        values.push(v);
                        2
                    }
                    Err(_) => 3,
                }
            }
            op @ (4 | 5) => {
                if op == 4 {
                    values = vec![a.value.clone(); index];
                }
                let mut out = Vec::with_capacity(index);
                let mut dst = vec![0; a.name.len() + 256];
                for (id, value) in rows.iter().zip(values).take(index) {
                    let n = cl_ffi::cl_styles_class_longhand(
                        a.name.as_bytes(),
                        u32::from(*id),
                        &mut dst,
                    )
                    .unwrap();
                    if n == 0 {
                        return None;
                    }
                    assert_ne!(n, u32::MAX);
                    let name = std::str::from_utf8(&dst[..n as usize]).unwrap().into();
                    out.push(Attr {
                        name,
                        value,
                        ..a.clone()
                    });
                }
                assert_eq!(out.len(), index);
                return Some(out);
            }
            _ => panic!("invalid class projection"),
        };
    }
}

fn four_sided(rows: &[exact_kernel_style::StyleId]) -> bool {
    let ids: Vec<_> = rows.iter().map(|r| *r as u8).collect();
    let result = cl_ffi::cl_values_four_sided(&ids).unwrap();
    crate::tags::record("four_sided");
    result
}
