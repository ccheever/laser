use super::*;
use std::cell::{Cell, RefCell};
include!("declaration_project.rs");
thread_local! {
    static SPLIT:Cell<bool>=const{Cell::new(false)};
    static FAIL:Cell<u8>=const{Cell::new(0)};
    static CALLS:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
}
fn service(op: u8, at: Span) -> Result<(), LowerError> {
    let n = CALLS.with(|c| {
        let mut b = c.borrow_mut();
        b.push(op);
        b.len()
    });
    if FAIL.get() as usize == n {
        return err("sentinel", "", at);
    }
    Ok(())
}
mod shorthands {
    use super::*;
    pub(super) use crate::rows;
    fn sides(_: &str, v: &Expr) -> Result<Option<Vec<Expr>>, LowerError> {
        service(2, v.span())?;
        Ok(SPLIT
            .get()
            .then(|| (1..=4).map(|k| Expr::Number(k as f64, v.span())).collect()))
    }
    pub(super) fn component(v: &Expr, _: &str, index: usize) -> Result<Expr, LowerError> {
        service(3, v.span())?;
        Ok(Expr::Number((index + 5) as f64, v.span()))
    }
    include!("style_values_body.rs");
}
fn sample(name: &str, v: &Expr, split: bool, stop: u8) {
    SPLIT.set(split);
    FAIL.set(stop);
    let (text, nodes, _) = project(v);
    let mut input = vec![split.into(), stop, nodes.len() as u8];
    input.extend(nodes.iter().map(|&n| u8::try_from(n).unwrap()));
    input.extend(text);
    let result = shorthands::style_values(name, v);
    let calls = CALLS.with(|c| c.take());
    let mut out = vec![calls.len() as u8];
    out.extend(calls);
    let status = match result {
        Err(e) => {
            assert_eq!(e.id, "sentinel");
            assert_eq!(e.span, v.span());
            1
        }
        Ok(rows) => {
            for (id, value) in rows {
                assert_eq!(v.span(), value.span());
                out.push(id as u8);
                out.push(if &value == v {
                    0
                } else if let Expr::Number(n, _) = value {
                    n as u8
                } else {
                    panic!()
                });
            }
            0
        }
    };
    emit("style_values", name, &input, status, &out);
}
pub fn run() {
    // A name alone reaches only valid shorthand families. Check the
    // family predicate on arbitrary ordered style IDs as well.
    use exact_kernel_style::StyleId::*;
    for rows in [
        &[Width, Width][..],
        &[Width, Width, Width, Width],
        &[PaddingTop, PaddingRight, PaddingBottom, PaddingLeft],
        &[PaddingTop, PaddingLeft, PaddingBottom, PaddingRight],
        &[PaddingLeft, PaddingRight],
        &[PaddingRight, PaddingLeft],
        &[PaddingTop, PaddingBottom],
        &[PaddingTop, PaddingTop],
        &[],
        &[PaddingLeft],
        &[PaddingTop, PaddingRight, PaddingBottom],
    ] {
        let ids: Vec<_> = rows.iter().map(|r| *r as u8).collect();
        emit(
            "style_family",
            "",
            &ids,
            u64::from(crate::values::four_sided(rows)),
            &[],
        );
    }

    let sp = Span::point(71, 4);
    let id = Expr::Ident("value".into(), sp);
    let text = Expr::Str("none".into(), sp);
    for name in [
        "padding",
        "margin",
        "border-width",
        "border-style",
        "border-color",
        "inset",
        "scroll-padding",
        "scroll-margin",
        "border-radius",
        "-exact-hit-slop",
        "hit-slop",
        "hitSlop",
        "gap",
        "overflow",
        "overscroll-behavior",
        "padding-inline",
        "padding-block",
        "margin-inline",
        "margin-block",
        "border",
        "border-top",
        "border-left",
        "border-right",
        "border-bottom",
        "outline",
        "column-rule",
        "vertical-align",
        "font",
        "columns",
        "text-decoration",
        "text-box",
        "text-box-edge",
        "scroll-timeline",
        "view-timeline",
        "column-count",
        "column-rule-width",
        "resize",
        "appearance",
        "color",
        "width",
        "scale",
        "flex",
        "font-style",
        "role",
        "class",
        "aria-label",
        "opacity",
        "unknown",
        "",
    ] {
        for v in [
            &id,
            &text,
            &Expr::None(sp),
            &Expr::Ternary(
                Box::new(id.clone()),
                Box::new(id.clone()),
                Box::new(text.clone()),
                sp,
            ),
        ] {
            for split in [false, true] {
                for stop in [0, 1, 2, 3, 7] {
                    sample(name, v, split, stop);
                }
            }
        }
    }
}
