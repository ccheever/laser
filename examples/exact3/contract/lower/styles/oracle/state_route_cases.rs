use super::*;
use crate::states::{StateTarget, refusal};
use contract_syntax::state::state_of;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static CHECKS: RefCell<Vec<Span>> = const { RefCell::new(Vec::new()) };
}
mod shorthands {
    use super::*;
    pub(super) fn computed_list<'e>(
        name: &str,
        value: &'e Expr,
        body: &dyn Fn(&str) -> Option<&'e Expr>,
    ) -> Result<(), LowerError> {
        CHECKS.with(|checks| checks.borrow_mut().push(value.span()));
        crate::side_cases::computed_list(name, value, body)
    }
}
#[derive(Default)]
struct Context<'a> {
    fns: BTreeMap<String, ((), &'a Expr)>,
}
impl Context<'_> {
    fn route<'s>(
        &self,
        expanded: &'s [Attr],
        target: Option<StateTarget>,
        class_len: usize,
    ) -> Result<Option<(Span, Vec<(&'s str, Attr, bool)>, Vec<Attr>)>, LowerError> {
        include!("state_route_body.rs")
    }
}

fn sample(names: &[&str], target: Option<StateTarget>, id: u8, cut: usize) {
    let mut input = vec![id, cut as u8];
    let mut attrs = vec![];
    for (i, &name) in names.iter().enumerate() {
        let span = Span::point(44, i as u32 + 1);
        attrs.push(Attr {
            name: name.to_string(),
            value: Expr::Str("red".into(), span),
            span,
            written: true,
        });
        input.extend((name.len() as u32).to_le_bytes());
        input.extend(name.as_bytes());
    }
    let index = |s| attrs.iter().position(|a| a.span == s).unwrap();
    let result = Context::default().route(&attrs, target, cut);
    let checks = CHECKS.with(|c| c.take());
    let mut data = vec![];
    let status = match result {
        Ok(None) => {
            assert!(checks.is_empty());
            0
        }
        Ok(Some((span, parts, base))) => {
            data.push((index(span) + 1) as u8);
            for attr in &attrs {
                if let Some((state, row, inherited)) =
                    parts.iter().find(|(_, r, _)| r.span == attr.span)
                {
                    assert_eq!(format!(":{state} {}", row.name), attr.name);
                    data.extend([
                        (state.len() + 1) as u8,
                        u8::from(*inherited),
                        u8::from(checks.contains(&attr.span)),
                    ]);
                } else {
                    assert!(base.contains(attr));
                    data.extend([255, 0, 0]);
                }
            }
            1
        }
        Err(e) => {
            let action = match e.id {
                "lower-state-target" => {
                    assert!(checks.is_empty());
                    2
                }
                "lower-state-press-paint" => 3,
                _ => panic!("unexpected {names:?} {e:?}"),
            };
            data.push(index(e.span) as u8);
            data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            action
        }
    };
    emit("state_route", "", &input, status, &data);
}

pub fn run() {
    use StateTarget::*;
    for names in [
        &[
            "x",
            ":focus-visible outline",
            ":active opacity",
            ":active opacity",
            "-exact-press-opacity",
        ][..],
        &[":active opacity", ":disabled color", "-exact-press-opacity"],
        &["-exact-press-opacity", ":active opacity", ":active opacity"],
        &[
            ":active opacity",
            ":active scale",
            "-exact-press-opacity-to",
        ],
        &[
            ":focus-visible outline",
            ":focus-visible outline-width",
            ":focus-visible outline-color",
            ":focus-visible outline-style",
            ":focus-visible outline-offset",
        ],
        &[
            ":focus-visible outline-offset",
            ":focus-visible color",
            ":hover color",
        ],
        &[":hover outline"],
        &[
            ":checked border-color",
            ":disabled border-color",
            ":hover border-color",
            "border-color",
        ],
        &[
            ":active color",
            "::placeholder color",
            ":active background-color",
        ],
        &["disabled", ":disabled opacity", "-exact-press-opacity"],
        &["color", ":hover opacity", "-exact-press-opacity"],
        &[
            "",
            ":unknown opacity",
            "::placeholder color",
            ":active",
            ":checked",
            ":activeX color",
        ],
        &[],
    ] {
        for cut in 0..=names.len() {
            for (id, target) in [
                None,
                Some(NativeFocusOutline),
                Some(NativeControl),
                Some(NativeButton),
                Some(ListRow),
            ]
            .into_iter()
            .enumerate()
            {
                sample(names, target, id as u8, cut);
            }
        }
    }
}
