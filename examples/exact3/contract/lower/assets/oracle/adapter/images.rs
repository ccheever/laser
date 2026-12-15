use crate::{LowerError, err};
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::PropId;

pub(crate) fn hint(name: &str) -> Option<PropId> {
    let v = asset_ffi::cl_images_hint(name.as_bytes()).unwrap();
    #[cfg(test)]
    tests::record(|w| {
        w.lookups += 1;
        w.comparisons += (v >> 32) as usize
    });
    let wire = u16::try_from(v & u64::from(u32::MAX)).expect("K property id");
    PropId::from_wire(wire).filter(|_| wire != 0)
}

pub(crate) fn check_tag(tag: &str, attrs: &[Attr]) -> Result<(), LowerError> {
    let mut text = String::new();
    let ends: Vec<_> = attrs
        .iter()
        .map(|a| {
            text.push_str(&a.name);
            u32::try_from(text.len()).expect("asset offset exceeds u32")
        })
        .collect();
    let mut w = [0; 3];
    let mut dst = vec![0; text.len() + 128];
    let n =
        asset_ffi::cl_images_check_tag(tag.as_bytes(), text.as_bytes(), &ends, &mut w, &mut dst)
            .unwrap();
    #[cfg(test)]
    {
        let observer = tests::lookup(tests::Caller::CheckTag, hint);
        if std::ptr::fn_addr_eq(observer, hint as fn(&str) -> Option<PropId>) {
            tests::record(|work| {
                work.lookups += w[0] as usize;
                work.comparisons += w[1] as usize
            });
        } else {
            for a in &attrs[..w[0] as usize] {
                let _ = observer(&a.name);
            }
        }
    }
    if n == 0 {
        return Ok(());
    }
    dst.truncate(w[2] as usize);
    err(
        "lower-attr-tag",
        String::from_utf8(dst).unwrap(),
        attrs[n as usize - 1].span,
    )
}

pub(crate) fn check_value(
    prop: PropId,
    allowed: &[&str],
    value: &Expr,
    span: Span,
) -> Result<(), LowerError> {
    let mut text = String::new();
    let ends: Vec<_> = allowed
        .iter()
        .map(|x| {
            text.push_str(x);
            u32::try_from(text.len()).expect("asset offset exceeds u32")
        })
        .collect();
    let mut expr = vec![];
    let mut stack = vec![value];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Str(x, _) => {
                expr.push(0);
                expr.extend(
                    (u32::try_from(x.len()).expect("asset offset exceeds u32")).to_le_bytes(),
                );
                expr.extend(x.as_bytes())
            }
            Expr::Ternary(_, a, b, _) => {
                expr.push(1);
                stack.extend([&**b, &**a])
            }
            Expr::Match { some, none, .. } => {
                expr.push(2);
                stack.extend([&**none, &**some])
            }
            Expr::Typed(x, _, _) => {
                expr.push(3);
                stack.push(x)
            }
            Expr::Let { body, .. } => {
                expr.push(4);
                stack.push(body)
            }
            _ => expr.push(5),
        }
    }
    let mut dst = vec![0; prop.name().len() + text.len() + 2 * ends.len() + 128];
    let n = asset_ffi::cl_images_check_value(
        prop.name().as_bytes(),
        text.as_bytes(),
        &ends,
        &expr,
        &mut dst,
    )
    .unwrap();
    if n == 0 {
        return Ok(());
    }
    dst.truncate(n as usize);
    err("lower-attr-value", String::from_utf8(dst).unwrap(), span)
}
