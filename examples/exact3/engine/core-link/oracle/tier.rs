use super::{link, projection::*};
use exact_plan::Plan;
use std::collections::BTreeSet;

fn tier(p: &Plan, skip: Option<BTreeSet<u32>>) {
    let rows = link::tier2::promotions_skipping(p, skip.as_ref());
    let q = Query::tier2(p, skip.as_ref().unwrap_or(&BTreeSet::new()));
    let mut expected = Vec::new();
    for r in &rows {
        let prop = match r.property {
            "overflow_wrap" => 87,
            "text_wrap_style" => 204,
            "wrap_flow" => 92,
            "shape_outside" => 93,
            "shape_margin" => 94,
            "text_align" => 68,
            "padding_top" => 6,
            "padding_right" => 7,
            "padding_bottom" => 8,
            "padding_left" => 9,
            "margin_top" => 10,
            "margin_right" => 11,
            "margin_bottom" => 12,
            "margin_left" => 13,
            "border_width_top" => 43,
            "border_width_right" => 44,
            "border_width_bottom" => 45,
            "border_width_left" => 46,
            _ => panic!("{}", r.property),
        };
        let reason = match r.reason {
            "non-atomic inline box edges" => 256,
            "CSS text-align: justify" => 324,
            "CSS overflow-wrap: anywhere (min-content and line breaks)" => 343,
            "CSS text-wrap: balance" => 460,
            "CSS exclusions wrap-flow" => 348,
            "CSS shapes shape-outside" => 349,
            "CSS shapes shape-margin" => 350,
            _ => panic!("{}", r.reason),
        };
        expected.extend([r.node, prop, reason]);
        for (id, s) in [(prop, r.property), (reason, r.reason)] {
            println!("{}", serde_json::json!(["dictionary", id, s]));
        }
    }
    if skip.is_none() {
        assert_eq!(rows, link::plan_tier2_text_promotions(p));
        assert_eq!(!rows.is_empty(), link::plan_needs_tier2_text(p));
    }
    println!(
        "{}",
        serde_json::json!([
            "tier",
            q.a,
            q.text,
            kinds(p),
            &parents(p)[..p.nodes.len()],
            skip.is_some(),
            expected
        ])
    );
}

pub fn cases() {
    for n in [1,2,3,5] {
        let p = super::shared_bindings::plan(n);
        assert_eq!(link::plan_tier2_text_promotions(&p).len(),n);
        assert!(link::plan_needs_tier2_text(&p));
        tier(&p,None);
        tier(&p,Some(BTreeSet::from([0])));
    }
    for source in [
        "component App\n  view\n    text \"Balanced headline\" text-wrap=\"balance\"\n",
        "component App\n  view\n    view display=\"grid\" grid-template-columns=\"120px 1fr\"\n      text \"Left\" text-wrap=\"balance\"\n      text \"Right\"\n",
        "component App\n  view\n    text \"Hello\"\n",
        "component App\n  view\n    text\n      text \"Hello \"\n      strong \"world\"\n",
        "component App\n  view\n    column\n      view\n        text \"Text\" text-align=\"justify\" overflow-wrap=\"anywhere\"\n      text \"Other\" text-wrap=\"balance\"\n",
    ] {
        let mut p=contract::compile(source).unwrap();
        super::features(&p);
        tier(&p,None);
        let n=p.nodes.len();
        for i in 0..n {
            let old=p.nodes.to_mut()[i].node_type;
            p.nodes.to_mut()[i].node_type=7;
            tier(&p,None);
            tier(&p,Some(BTreeSet::new()));
            tier(&p,Some(BTreeSet::from([i as u32,999])));
            p.nodes.to_mut()[i].node_type=old;
        }
    }
}
