use crate::{LowerError, values_stream::Stream};
use contract_syntax::{Attr, Expr};
pub(crate) fn lower(
    tag: &str,
    in_svg: bool,
    attrs: &[Attr],
) -> Result<Option<Vec<Attr>>, LowerError> {
    let s = Stream::new(attrs, "");
    let mask: Vec<_> = attrs
        .iter()
        .map(|a| crate::native::leftover(tag, a) as u8)
        .collect();
    let mut dst = vec![0; 2048 + 4 * s.text.len()];
    let mut meta = [0; 5];
    let mut plan = vec![0; 7 * s.rows.len() / 3];
    let r = cl_ffi::cl_box_transform(
        tag.as_bytes(),
        in_svg,
        crate::svg::is_element(tag),
        &s.text,
        &s.rows,
        &mask,
        &mut meta,
        &mut plan,
        &mut dst,
    )
    .unwrap();
    crate::values_ffi::trace("box_transform");
    if r == 0 {
        return Ok(None);
    }
    let i = meta[0] as usize;
    let attr = &attrs[i];
    assert!(r >> 32 == 1 || r >> 32 == 2);
    if r >> 32 == 2 {
        return crate::err(
            "lower-attr-tag",
            std::str::from_utf8(&dst[..r as u32 as usize]).unwrap(),
            attr.span,
        );
    }
    let mut stack = vec![&attr.value];
    let mut nodes = vec![];
    while let Some(e) = stack.pop() {
        nodes.push(e);
        match e {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => stack.extend([b.as_ref(), a.as_ref()]),
            Expr::Let { body, .. } => stack.push(body),
            _ => {}
        }
    }
    let mut result = attrs.to_vec();
    result.splice(
        i..=i,
        meta[2..2 + meta[1] as usize].iter().map(|&j| {
            let mut built: Vec<Option<Expr>> = vec![None; nodes.len()];
            for k in (0..nodes.len()).rev() {
                let p = k * 7 + 1 + 2 * j as usize;
                let e = nodes[(plan[p] >> 32) as usize];
                let payload = plan[p + 1];
                let span = e.span();
                let value = match plan[p] as u32 {
                    0 => Expr::None(span),
                    1 => Expr::Str(
                        std::str::from_utf8(
                            &dst[(payload >> 32) as usize..payload as u32 as usize],
                        )
                        .unwrap()
                        .into(),
                        span,
                    ),
                    2 => Expr::Number(f64::from_bits(payload), span),
                    3 => {
                        let a = Box::new(built[k + 1].take().unwrap());
                        let b = Box::new(built[payload as usize].take().unwrap());
                        match e {
                            Expr::Ternary(cond, ..) => Expr::Ternary(cond.clone(), a, b, span),
                            Expr::Match { subject, var, .. } => Expr::Match {
                                subject: subject.clone(),
                                var: var.clone(),
                                some: a,
                                none: b,
                                span,
                            },
                            _ => unreachable!(),
                        }
                    }
                    4 => match e {
                        Expr::Let { name, value, .. } => Expr::Let {
                            name: name.clone(),
                            value: value.clone(),
                            body: Box::new(built[k + 1].take().unwrap()),
                            span,
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                built[k] = Some(value);
            }
            Attr {
                name: ["translate", "rotate", "scale"][j as usize].into(),
                value: built[0].take().unwrap(),
                ..attr.clone()
            }
        }),
    );
    Ok(Some(result))
}
