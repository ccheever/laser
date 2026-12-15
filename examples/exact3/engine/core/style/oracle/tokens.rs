use super::{
    CoreFault, Selector, StyleOperand, StylePropId as P, StyleRule, StyleValue, StyleValue as V,
};
struct TokenWork;
impl TokenWork {
    fn visit(&self) {}
}
type Token = (u16, Option<StyleValue>);
struct ComputedStyle {
    tokens: Vec<Token>,
}
include!("parent.rs");
#[path = "private_tokens.rs"]
mod reference;

fn declaration(property: P, value: V) -> StyleRule {
    StyleRule {
        property,
        selector: Selector::default(),
        specificity: 1,
        order: 0,
        operand: StyleOperand::Value(value),
    }
}
fn run(
    mut rules: Vec<StyleRule>,
    parent: Option<&ComputedStyle>,
    data: &mut Vec<u8>,
) -> ComputedStyle {
    rules.sort_by_key(|r| (r.specificity, r.order));
    data.push(rules.len() as u8);
    let mut local = vec![];
    for (i, r) in rules.into_iter().enumerate() {
        let key = r.property.0 & 0x7fff;
        let (target, v) = match r.operand {
            StyleOperand::Value(v) => (255, Some(v)),
            StyleOperand::Var { token, fallback } => (token as u8, fallback),
            _ => unreachable!(),
        };
        let byte = match v {
            Some(V::Length(n)) => n as u8,
            None => 0,
            _ => unreachable!(),
        };
        data.extend([key as u8, target, v.is_some() as u8, byte]);
        local.push(reference::declaration(key, i, r.operand));
    }
    let tokens = reference::resolve_tokens(local, parent, &TokenWork).unwrap();
    data.push(tokens.len() as u8);
    for &(k, v) in &tokens {
        data.push(k as u8);
        match v {
            Some(V::Length(n)) => data.extend([1, n as u8]),
            None => data.extend([0, 0]),
            _ => unreachable!(),
        }
    }
    ComputedStyle { tokens }
}
pub fn collect() {
    let mut data = vec![];
    include!("draw.rs");
    std::fs::write("tokens.bin", &data).unwrap();
    let mut chains = vec![];
    for n in [10u16, 100, 1000] {
        for tail in [None, Some(0), Some(n / 2), Some(n - 1)] {
            let mut rows = vec![reference::declaration(
                0,
                0,
                StyleOperand::Value(V::Length(-1)),
            )];
            for i in (0..n).rev() {
                let token = if i + 1 < n { i + 1 } else { tail.unwrap_or(n) };
                rows.push(reference::declaration(
                    i,
                    rows.len(),
                    StyleOperand::Var {
                        token,
                        fallback: Some(V::Length(i.into())),
                    },
                ));
            }
            let out = reference::resolve_tokens(rows, None, &TokenWork).unwrap();
            chains.extend([u32::from(n), u32::from(tail.unwrap_or(n))]);
            for (i, v) in out {
                chains.push(match v {
                    Some(V::Length(n)) => n as u32,
                    None => u32::MAX,
                    _ => unreachable!(),
                });
                assert!(i < n);
            }
        }
    }
    super::save("chains", chains);
}
