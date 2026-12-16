use crate::bridge::{ffi, kinds, parents, Query};
pub use exact_core_plan::{format_tier2_promotion_diagnostic, tier2_carried_style, Tier2Promotion};
use exact_plan::Plan;
use std::collections::BTreeSet;

fn name(id: u32) -> &'static str {
    let mut buf = [0; 128];
    let n = ffi::cl_dictionary(id, &mut buf).unwrap();
    match std::str::from_utf8(&buf[..n as usize]).unwrap() {
        "CSS exclusions wrap-flow" => "CSS exclusions wrap-flow",
        "CSS overflow-wrap: anywhere (min-content and line breaks)" => {
            "CSS overflow-wrap: anywhere (min-content and line breaks)"
        }
        "CSS shapes shape-margin" => "CSS shapes shape-margin",
        "CSS shapes shape-outside" => "CSS shapes shape-outside",
        "CSS text-align: justify" => "CSS text-align: justify",
        "CSS text-wrap: balance" => "CSS text-wrap: balance",
        "border_width_bottom" => "border_width_bottom",
        "border_width_left" => "border_width_left",
        "border_width_right" => "border_width_right",
        "border_width_top" => "border_width_top",
        "margin_bottom" => "margin_bottom",
        "margin_left" => "margin_left",
        "margin_right" => "margin_right",
        "margin_top" => "margin_top",
        "non-atomic inline box edges" => "non-atomic inline box edges",
        "overflow_wrap" => "overflow_wrap",
        "padding_bottom" => "padding_bottom",
        "padding_left" => "padding_left",
        "padding_right" => "padding_right",
        "padding_top" => "padding_top",
        "shape_margin" => "shape_margin",
        "shape_outside" => "shape_outside",
        "text_align" => "text_align",
        "text_wrap_style" => "text_wrap_style",
        "wrap_flow" => "wrap_flow",
        _ => panic!("unrecognized tier2 literal"),
    }
}

// A binding can occur in multiple ranges. Each occurrence can produce
// one triple. A nonempty loan also supports reply instrumentation.
fn site_loan(p: &Plan) -> Vec<u32> {
    let occurrences: usize = p.nodes.iter().map(|n| n.bindings.len as usize).sum();
    vec![0; 3 * occurrences.max(1)]
}

pub fn promotions_skipping(p: &Plan, skip_nodes: Option<&BTreeSet<u32>>) -> Vec<Tier2Promotion> {
    let mut q = Query::tier2(p, skip_nodes.unwrap_or(&BTreeSet::new()));
    let mut sites = site_loan(p);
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
    let mut sites = site_loan(p);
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
    let mut sites = site_loan(p);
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
