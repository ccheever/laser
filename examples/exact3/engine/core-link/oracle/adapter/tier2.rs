use crate::bridge::{ffi, kinds, parents, Query};
pub use exact_core_plan::{format_tier2_promotion_diagnostic, tier2_carried_style, Tier2Promotion};
use exact_plan::Plan;
use std::{collections::BTreeSet, sync::OnceLock};

fn name(id: u32) -> &'static str {
    static WORDS: [OnceLock<String>; 512] = [const { OnceLock::new() }; 512];
    WORDS[id as usize].get_or_init(|| {
        let mut buf = [0; 128];
        let end = ffi::cl_dictionary(id, &mut buf).unwrap();
        String::from_utf8(buf[..end as usize].to_vec()).unwrap()
    })
}

pub fn promotions_skipping(p: &Plan, skip_nodes: Option<&BTreeSet<u32>>) -> Vec<Tier2Promotion> {
    let mut q = Query::tier2(p, skip_nodes.unwrap_or(&BTreeSet::new()));
    let mut sites = vec![0; 3 * p.bindings.len().max(1)];
    let n = ffi::cl_promotions_skipping(
        &mut q.a,
        &q.text,
        &kinds(p),
        &parents(p)[..p.nodes.len()],
        skip_nodes.is_some(),
        &mut sites,
    )
    .unwrap();
    decode(&sites[..n as usize])
}

fn decode(sites: &[u32]) -> Vec<Tier2Promotion> {
    sites
        .chunks_exact(3)
        .map(|x| Tier2Promotion {
            node: x[0],
            property: name(x[1]),
            reason: name(x[2]),
        })
        .collect()
}

pub fn plan_tier2_text_promotions(p: &Plan) -> Vec<Tier2Promotion> {
    let mut q = Query::tier2(p, &BTreeSet::new());
    let mut sites = vec![0; 3 * p.bindings.len().max(1)];
    let n = ffi::cl_plan_tier2_text_promotions(
        &mut q.a,
        &q.text,
        &kinds(p),
        &parents(p)[..p.nodes.len()],
        &mut sites,
    )
    .unwrap();
    decode(&sites[..n as usize])
}

pub fn plan_needs_tier2_text(p: &Plan) -> bool {
    let mut q = Query::tier2(p, &BTreeSet::new());
    let mut sites = vec![0; 3 * p.bindings.len().max(1)];
    match ffi::cl_plan_needs_tier2_text(
        &mut q.a,
        &q.text,
        &kinds(p),
        &parents(p)[..p.nodes.len()],
        &mut sites,
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        _ => panic!("invalid display projection"),
    }
}
