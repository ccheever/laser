use crate::LowerError;
use crate::attribute_projection::*;
use crate::tables::tag_loan;
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;
pub(crate) fn check(
    attrs: &[Attr],
    stacks: bool,
    bounded: bool,
    span: Span,
) -> Result<(), LowerError> {
    let a = authored(attrs);
    let mut scratch = vec![0; a.len() + 64];
    let mut dst = [0; 512];
    let n = cl_ffi::cl_scroll_bounds(&a, stacks, bounded, &mut scratch, &mut dst).unwrap();
    if n == 0 {
        Ok(())
    } else {
        Err(error(&dst[..n as usize], span))
    }
}
pub(crate) fn stacks(tag: &str, fixed_rows: &[(StyleId, &str)], attrs: &[Attr]) -> bool {
    cl_ffi::cl_scroll_bounds_stacks(
        tag_loan(tag).as_bytes(),
        &style_rows(fixed_rows),
        &authored(attrs),
    )
    .unwrap()
}
pub(crate) fn insets_bound(attrs: &[Attr], inline: bool) -> bool {
    cl_ffi::cl_scroll_bounds_insets_bound(&authored(attrs), inline).unwrap()
}
pub(crate) fn shrinking_scroll(attrs: &[Attr], bounded: bool, scroller: bool) -> bool {
    let a = authored(attrs);
    checked(
        cl_ffi::cl_scroll_bounds_shrinking_scroll(
            &a,
            bounded,
            scroller,
            &mut vec![0; a.len() + 64],
        )
        .unwrap(),
    )
}
pub(crate) fn bounded_column(tag: &str, attrs: &[Attr], inherited: bool) -> bool {
    let a = authored(attrs);
    checked(
        cl_ffi::cl_scroll_bounds_bounded_column(
            tag_loan(tag).as_bytes(),
            &a,
            inherited,
            &mut vec![0; a.len() + 64],
        )
        .unwrap(),
    )
}

fn pages<T>(rows: &[T], fixed: bool, push: impl Fn(&mut Stream, &T)) -> Vec<u8> {
    let mut kept = Vec::new();
    for page in rows.chunks(8) {
        let mut a = Stream::new();
        a.data = kept;
        for row in page {
            push(&mut a, row);
        }
        if rows.len() <= 8 {
            return a.data;
        }
        kept = vec![0; a.data.len()];
        let n = cl_ffi::cl_scroll_bounds_page(&a.data, fixed, &mut kept).unwrap() as usize;
        assert!(n <= kept.len());
        kept.truncate(n);
    }
    kept
}
fn authored(rows: &[Attr]) -> Vec<u8> {
    pages(rows, false, |a, row| {
        let name = tag_loan(&row.name);
        match &row.value {
            Expr::Str(s, span) if s.len() > 64 => a.push(name, &Expr::Str(field(name, s), *span)),
            Expr::Call(_, _, s) | Expr::Template(_, s) => {
                a.push(name, &Expr::Ident(String::new(), *s))
            }
            v => a.push(name, v),
        }
    })
}
fn style_rows(rows: &[(StyleId, &str)]) -> Vec<u8> {
    pages(rows, true, |a, &(id, value)| {
        a.push(
            id.name(),
            &Expr::Str(field(id.name(), value), Span::default()),
        )
    })
}

// K requests byte offsets. Each loan ends on a scalar boundary.
// Use small windows to exercise the protocol on ordinary test inputs.
fn field(name: &str, value: &str) -> String {
    if value.len() <= 64 {
        return value.to_owned();
    }
    let mut st = [0u64; 21];
    let mut digits = [0; 817];
    let mut out = [0; 64];
    loop {
        let at = st[0] as usize;
        let phase = st[3];
        let end = value.floor_char_boundary(value.len().min(at + 4096));
        let n = cl_ffi::cl_scroll_bounds_piece(
            name.as_bytes(),
            &value.as_bytes()[at..end],
            value.len() as u64,
            &mut st,
            &mut digits,
            &mut out,
        )
        .unwrap();
        if n != 0 {
            return String::from_utf8(out[..n as usize - 1].to_vec()).unwrap();
        }
        assert!(st[0] as usize > at || st[3] != phase);
    }
}
