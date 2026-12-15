use super::*;
use contract_syntax::state::state_of;
use std::cell::RefCell;

struct Folded {
    attrs: Vec<Attr>,
    looks: (),
    disabled_look: bool,
    class_len: usize,
    base_len: usize,
    pressed: usize,
    early: Vec<usize>,
    by_class: Vec<bool>,
    folds: Vec<()>,
}
thread_local! {
    static TRACE: RefCell<Vec<Span>> = const { RefCell::new(Vec::new()) };
}
fn press_row(row: &Attr, _: &[Attr]) -> Result<Attr, LowerError> {
    TRACE.with(|trace| trace.borrow_mut().push(row.span));
    Ok(row.clone())
}
fn place(expanded: &[Attr], class_len: usize, count: usize) -> Result<Option<Folded>, LowerError> {
    let parts: Vec<_> = expanded.iter().filter_map(|a| state_of(&a.name)).collect();
    let base: Vec<_> = expanded
        .iter()
        .filter(|a| state_of(&a.name).is_none())
        .cloned()
        .collect();
    let looks = ();
    let folded: Vec<_> = (0..count)
        .map(|i| {
            let span = Span::point(128 + i as u32, 2);
            (
                "color".to_string(),
                Expr::None(span),
                span,
                true,
                i == 0,
                (),
            )
        })
        .collect();
    include!("state_place_body.rs")
}

fn sample(names: &[&str], cut: usize, count: usize) {
    let mut keys = vec![];
    let mut attrs = vec![];
    for (i, &name) in names.iter().enumerate() {
        let span = Span::point(i as u32 + 1, 3);
        attrs.push(Attr {
            name: name.to_string(),
            value: Expr::None(span),
            span,
            written: true,
        });
        keys.extend((name.len() as u32).to_le_bytes());
        keys.extend(name.as_bytes());
    }
    let base: Vec<_> = attrs
        .iter()
        .filter(|a| state_of(&a.name).is_none())
        .cloned()
        .collect();
    let mut input = vec![cut as u8, count as u8, disabled_look::styled(&base).into()];
    input.extend(keys);
    let result = place(&attrs, cut, count).unwrap().unwrap();
    let trace = TRACE.with(|t| t.take());
    let mut data = vec![
        result.attrs.len() as u8,
        result.class_len as u8,
        result.base_len as u8,
        result.pressed as u8,
        result.disabled_look.into(),
        result.early.len() as u8,
        trace.len() as u8,
    ];
    let index = |span| attrs.iter().position(|a| a.span == span).unwrap() as u8;
    for (i, attr) in result.attrs.iter().enumerate() {
        if i >= result.base_len && i < result.pressed {
            data.push(128 + (i - result.base_len) as u8);
        } else {
            data.push(index(attr.span));
        }
    }
    data.extend(result.by_class.iter().map(|&b| u8::from(b)));
    data.extend(result.early.iter().map(|&at| at as u8));
    data.extend(trace.into_iter().map(index));
    emit("state_place", "", &input, result.attrs.len() as u64, &data);
}

pub fn run() {
    let a = ":active scale";
    let b = ":active opacity";
    let c = ":active color";
    for names in [
        &[a, "color", b, a, "opacity", c, b][..],
        &["opacity", "disabled", a, "x", b],
        &[a, b, ":disabled color", "x", a, "y", c],
        &[a, a, b, c, a, b, "x"],
        &["x", a, "y", b, "z", c],
        &[
            "::placeholder color",
            ":hover color",
            a,
            ":checked opacity",
            b,
        ],
        &[
            "x",
            "y",
            ":active",
            ":unknown scale",
            ":focus-visible color",
        ],
        &[a, "x"],
        &[a],
        &["x"],
        &[],
    ] {
        for cut in 0..=names.len() + 1 {
            for count in [0, 1, 2] {
                sample(names, cut, count);
            }
        }
    }
}
