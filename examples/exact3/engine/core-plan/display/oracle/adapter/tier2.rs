use crate::display_bridge::{Query, ffi};
use exact_plan::Plan;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tier2Promotion {
    pub node: u32,
    pub property: &'static str,
    pub reason: &'static str,
}

// Materialize the immutable K dictionary once for Rust's &'static str ABI.
fn name(id: u32) -> &'static str {
    static WORDS: [std::sync::OnceLock<String>; 512] = [const { std::sync::OnceLock::new() }; 512];
    WORDS[id as usize].get_or_init(|| Query::from(vec![id]).string(4, 128))
}

pub fn tier2_carried_style(id: u32) -> bool {
    ffi::cp_tier2_carried_style(id).unwrap()
}

pub fn tier2_text_promotions(p: &Plan, skip: &BTreeSet<u32>) -> Vec<Tier2Promotion> {
    // Each binding visit occupies four projected words and emits at most
    // three. Different nodes may refer to the same range of bindings.
    let q = Query::tier2(p, skip);
    q.words(1, q.a.len())
        .chunks_exact(3)
        .map(|w| Tier2Promotion {
            node: w[0],
            property: name(w[1]),
            reason: name(w[2]),
        })
        .collect()
}

pub fn needs_tier2_text(p: &Plan) -> bool {
    Query::tier2(p, &BTreeSet::new()).flag(2)
}

pub fn format_tier2_promotion_diagnostic(rows: &[Tier2Promotion]) -> String {
    let q = Query::diagnostic(rows.iter().map(|r| (r.node, r.property, r.reason)));
    q.string(3, q.text.len() + 32 + 32 * rows.len())
}
