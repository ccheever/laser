use super::*;
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Clone)]
struct Choice;
impl Choice {
    fn row(_: &Expr, _: Span) -> Self {
        unreachable!()
    }
    fn unwritten(_: Span) -> Self {
        unreachable!()
    }
    fn choose(
        _: Expr,
        _: Self,
        _: Self,
        _: Option<&str>,
        _: Option<Span>,
    ) -> Result<Self, LowerError> {
        unreachable!()
    }
}
#[derive(Default)]
struct Fold {
    base: Option<(Span, String)>,
    parts: Vec<(&'static str, Span)>,
    selection: Option<Choice>,
}
thread_local! {
    static TRACE:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
}
fn longhands(row: &Attr) -> Result<Vec<(String, Expr)>, LowerError> {
    TRACE.with(|t| t.borrow_mut().push(row.span.line as u8));
    Ok(vec![(row.name.clone(), row.value.clone())])
}
fn base_of(_: &[Attr], _: &str) -> Result<Option<(Expr, usize)>, LowerError> {
    Ok(None)
}
fn metric_in(_: &Expr) -> bool {
    false
}
fn choose(condition: Expr, v: Expr, under: Expr, _: Span) -> Result<Expr, LowerError> {
    TRACE.with(|t| {
        t.borrow_mut().extend([
            condition.span().line as u8,
            if matches!(under, Expr::None(..)) {
                0
            } else {
                under.span().line as u8
            },
        ])
    });
    Ok(v)
}
struct Lowerer {
    sites: Option<()>,
}
impl Lowerer {
    fn run(
        &self,
        parts: Vec<(&str, Attr, bool)>,
        disabled: Option<Expr>,
        checked: Option<Expr>,
    ) -> Result<Vec<u8>, LowerError> {
        let base = vec![];
        let implied: &[(&str, Expr)] = &[];
        let choices: BTreeMap<String, Choice> = BTreeMap::new();
        include!("state_order_body.rs")
    }
}
fn sample(list: &[(u8, u8)], mask: u8, cut: usize) {
    let states = ["active", "hover", "focus-visible", "checked", "disabled"];
    let mut keys = vec![];
    let mut input = vec![mask, cut as u8, list.len() as u8];
    let parts = list
        .iter()
        .enumerate()
        .map(|(i, &(s, key))| {
            let state = states[s as usize];
            keys.extend((state.len() as u32).to_le_bytes());
            keys.extend(state.as_bytes());
            input.push(key);
            let span = Span::point(i as u32 + 1, 1);
            let row = Attr {
                name: char::from(key).to_string(),
                value: Expr::Bool(true, span),
                span,
                written: true,
            };
            (state, row, i < cut)
        })
        .collect();
    input.extend(keys);
    let checked = (mask & 1 != 0).then(|| Expr::Bool(true, Span::point(1, 1)));
    let disabled = (mask & 2 != 0).then(|| Expr::Bool(true, Span::point(2, 1)));
    let out = Lowerer { sites: None }
        .run(parts, disabled, checked)
        .unwrap();
    emit("state_order", "", &input, 0, &out);
}
pub fn run() {
    for list in [
        &[
            (4, 65),
            (3, 66),
            (1, 65),
            (2, 66),
            (1, 67),
            (4, 66),
            (3, 65),
            (2, 65),
            (1, 65),
            (0, 65),
        ][..],
        &[
            (0, 65),
            (2, 65),
            (1, 65),
            (2, 66),
            (2, 65),
            (2, 65),
            (1, 66),
            (3, 65),
            (4, 65),
        ],
        &[
            (4, 65),
            (4, 66),
            (3, 65),
            (3, 67),
            (4, 65),
            (3, 65),
            (3, 66),
            (4, 68),
            (3, 65),
        ],
        &[(2, 65), (0, 65), (0, 66), (2, 65)],
        &[(3, 65), (4, 65)],
        &[(4, 65), (3, 65)],
        &[(0, 65)],
        &[],
    ] {
        for mask in 0..4 {
            for cut in 0..=list.len() {
                sample(list, mask, cut);
            }
        }
    }
}
