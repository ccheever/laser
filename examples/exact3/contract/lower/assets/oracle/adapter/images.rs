use crate::{LowerError, err};
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::PropId;

// All hint and tag spellings have at most 23 bytes. Cutting the
// final UTF-8 scalar leaves at least 29 bytes on a longer spelling.
fn prefix(s: &str) -> &str {
    &s[..s.floor_char_boundary(32)]
}

pub(crate) fn hint(name: &str) -> Option<PropId> {
    let v = asset_ffi::cl_images_hint(prefix(name).as_bytes()).unwrap();
    #[cfg(test)]
    tests::record(|w| {
        w.lookups += 1;
        w.comparisons += (v >> 32) as usize
    });
    let wire = u16::try_from(v & u64::from(u32::MAX)).expect("K property id");
    PropId::from_wire(wire).filter(|_| wire != 0)
}

pub(crate) fn check_tag(tag: &str, attrs: &[Attr]) -> Result<(), LowerError> {
    let mut remaining = attrs;
    loop {
        let (page, rest) = remaining.split_at(remaining.len().min(128));
        let mut text = String::new();
        let ends: Vec<_> = page
            .iter()
            .map(|a| {
                text.push_str(prefix(&a.name));
                u32::try_from(text.len()).expect("asset offset exceeds u32")
            })
            .collect();
        let mut w = [0; 3];
        let mut dst = vec![0; text.len() + 128];
        let n = asset_ffi::cl_images_check_tag(
            prefix(tag).as_bytes(),
            text.as_bytes(),
            &ends,
            &mut w,
            &mut dst,
        )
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
                for a in &page[..w[0] as usize] {
                    let _ = observer(&a.name);
                }
            }
        }
        if n == 0 {
            if rest.is_empty() || w[0] == 0 {
                return Ok(());
            }
            remaining = rest;
            continue;
        }
        dst.truncate(w[2] as usize);
        return err(
            "lower-attr-tag",
            String::from_utf8(dst).unwrap(),
            page[n as usize - 1].span,
        );
    }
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
    // allowed is the static ImageHint schema. No case-insensitive
    // comparison can match a string longer than its entire vocabulary.
    let window = text.len() + 4;
    let mut cursor = [1, 0];
    let mut expr = vec![];
    let mut stack = vec![value];
    loop {
        expr.clear();
        for _ in 0..64 {
            let Some(e) = stack.pop() else { break };

            match e {
                Expr::Str(x, _) => {
                    let x = &x[..x.floor_char_boundary(window)];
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
            stack.is_empty(),
            &mut cursor,
            &mut dst,
        )
        .unwrap();
        if n == 0 {
            if stack.is_empty() {
                return Ok(());
            }
            continue;
        }
        dst.truncate(n as usize);
        return err("lower-attr-value", String::from_utf8(dst).unwrap(), span);
    }
}
