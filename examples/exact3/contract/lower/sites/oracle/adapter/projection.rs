use crate::Origin;
use contract_syntax::{AuthoredAttribute, Expr, Span, UnOp};
use exact_plan::{BindingKind, BindingsRow};
pub(crate) const ABSENT: u32 = u32::MAX;

pub(crate) fn coords(s: Span) -> [u32; 4] {
    [s.source_id, s.line, s.col, s.end_col]
}

pub(crate) fn bindings(rows: &[BindingsRow], origins: &[Origin]) -> Vec<u32> {
    let mut ids = std::collections::BTreeMap::new();
    rows.iter()
        .zip(origins)
        .flat_map(|(b, o)| {
            let (tag, written) = match o {
                Origin::Own(w) => (0, w.as_ref()),
                Origin::Class(_, w) => (1, w.as_ref()),
                Origin::Tag => (2, None),
                Origin::State { .. } => (3, None),
                Origin::Folded { .. } => (4, None),
            };
            let next = u32::try_from(ids.len()).expect("projection exceeds u32");
            let id = written.map_or(ABSENT, |v| *ids.entry(v.span).or_insert(next));
            [
                b.kind as u32,
                b.id as u32,
                b.expr.offset,
                b.expr.len,
                tag,
                id,
            ]
        })
        .collect()
}

pub(crate) struct Shape {
    pub words: [u32; 11],
    pub spans: Vec<Span>,
    pub bits: [u64; 2],
    pub rows: Vec<u32>,
    pub canonical: &'static str,
}

// Pack the two shallow syntax tags without deciding which combinations
// are eligible for a condition or for either result.
fn tag(value: &Expr) -> u32 {
    match value {
        Expr::Ident(..) => 1,
        Expr::Number(..) => 2,
        Expr::Unary(UnOp::Not, ..) => 3,
        Expr::Unary(UnOp::Neg, ..) => 4,
        _ => 0,
    }
}
fn syntax(value: &Expr) -> u32 {
    match value {
        Expr::Unary(_, child, _) => tag(value) + 8 * tag(child),
        _ => tag(value),
    }
}

impl Shape {
    pub fn from(site: &AuthoredAttribute<'_>) -> Self {
        let attr = site.attribute();
        let mut words = [ABSENT; 11];
        let mut spans = vec![];
        let mut bits = [0; 2];
        let mut id = |s: Span| {
            let i = u32::try_from(spans.len()).expect("projection exceeds u32");
            spans.push(s);
            i
        };
        words[0] = attr.written as u32;
        if let Expr::Ternary(c, y, n, _) = &attr.value {
            words[1] = 1;
            words[2] = syntax(c);
            if let Some((a, b)) = site.condition_range() {
                words[3] = id(a);
                words[4] = id(b);
            }
            for (i, e) in [y, n].iter().enumerate() {
                let at = 5 + i * 3;
                words[at] = syntax(e);
                let token = match &***e {
                    Expr::Unary(_, child, s) => {
                        words[at + 1] = id(*s);
                        child.as_ref()
                    }
                    other => other,
                };
                if let Expr::Number(value, s) = token {
                    words[at + 2] = id(*s);
                    bits[i] = value.to_bits();
                }
            }
        }
        let (rows, canonical) = match crate::tags::attr_valued(&attr.name, &attr.value) {
            Some(crate::tags::AttrTarget::Styles(ids)) => (
                ids.iter().map(|r| *r as u32).collect(),
                ids.first().map_or("", |r| r.name()),
            ),
            _ => (vec![], ""),
        };
        Self {
            words,
            spans,
            bits,
            rows,
            canonical,
        }
    }
}
pub(crate) fn conflicts(
    competing: &std::collections::BTreeSet<u16>,
    looks: &[(u8, Vec<BindingsRow>)],
) -> Vec<u32> {
    competing
        .iter()
        .map(|v| [BindingKind::Style as u32, *v as u32])
        .chain(
            looks
                .iter()
                .flat_map(|(_, v)| v.iter().map(|b| [b.kind as u32, b.id as u32])),
        )
        .flatten()
        .collect()
}
