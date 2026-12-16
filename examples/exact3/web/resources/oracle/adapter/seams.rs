// Separate Plan instances keep a previously cached Rust answer from
// satisfying the K comparison. Exercise the live adapters themselves.
use crate::{
    active, plan::Plan, resource_closure as slots, resource_heading as k,
    resource_original as reference,
};
use exact_plan::NodesId;

#[test]
fn web_resource_seams() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture");
    let mut counts = [0usize; 6];
    for fixture in [
        "navigation-shell/app",
        "tabs/app",
        "products/app",
        "feed/app",
        "requests/reuse",
        "src3-items/app",
        "state-inputs/app",
    ] {
        let compiled = contract::compile_path(&root.join(format!("{fixture}.contract"))).unwrap();
        let original = Plan::new(&compiled);
        let plan = Plan::new(&compiled);
        let writes = slots::writable(&plan);
        assert_eq!(
            writes,
            active::writable(&original)
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            "{fixture}"
        );
        let reached = slots::reached(&plan);
        assert_eq!(reached, active::reached(&original), "{fixture}");
        assert_eq!(
            slots::changing(&plan),
            active::changing_regions(&original),
            "{fixture}"
        );
        let key = k::outlet_key(&plan);
        assert_eq!(key, reference::outlet_key(&original), "{fixture}");
        counts[0] += 1;
        counts[1] += writes.len();
        counts[2] += reached.len();
        counts[3] += usize::from(key.is_some());
        for site in 0..plan.nodes.len() {
            let id = NodesId(site as u32);
            let shell = k::navigation_shell(&plan, id);
            assert_eq!(
                shell,
                reference::navigation_shell(&original, id),
                "{fixture} node {site}"
            );
            counts[4] += usize::from(shell);
        }
        for site in 0..plan.nodes.len() {
            assert_eq!(
                k::pane_inputs(&plan, site),
                reference::pane_inputs(&original, site),
                "{fixture} pane {site}"
            );
        }
    }
    for level in 0..=6 {
        let attr = if level == 0 {
            String::new()
        } else {
            format!(" aria-level={level}")
        };
        let source = format!("component App\n  view\n    text role=\"heading\"{attr} \"Title\"\n");
        let compiled = contract::compile(&source).unwrap();
        let original = Plan::new(&compiled);
        let plan = Plan::new(&compiled);
        for node in plan.nodes.iter() {
            let got = k::heading_tag(&plan, &node, &Default::default());
            assert_eq!(
                got,
                reference::heading_tag(&original, &node, &Default::default())
            );
            counts[5] += usize::from(got.unwrap().is_some());
        }
    }
    println!("plans, writes, slots, outlets, shells, headings {counts:?}");
    assert!(counts.into_iter().all(|n| n > 0));
}
