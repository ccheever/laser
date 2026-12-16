// Vary the already-computed branch ordinals. Keep the original web plan
// path traversal and the original style filters as the Rust oracle.
#[cfg(test)]
pub(crate) fn records_cases(cases: &mut Vec<serde_json::Value>) {
    use exact_kernel_style::StyleId;
    use serde_json::json;
    let (_dir, request) = crate::regressions_tests::fixture(
        "component App:\n  state shown = true\n  view:\n    column:\n      if shown:\n        column:\n          text \"Shown\" box-shadow=\"0px 2px 4px #555555\"\n      else:\n        text \"Hidden\"\n",
    );
    let plan = contract::compile_path(&request.app.join("app.contract")).unwrap();
    let view = crate::records_view::view(&plan);
    assert!(!view.arms.is_empty());
    let styles = [StyleId::BoxShadow, StyleId::PressHaptic].map(|id| {
        (
            id as u32,
            id.name(),
            crate::projection::styles::css_name(id),
        )
    });
    for ordinal in [None, Some(0), Some(1), Some(2)] {
        let p = Plan::new(&plan);
        let choices = ordinal
            .map(|i| (exact_plan::RegionsId(0), i))
            .into_iter()
            .collect();
        p.facts.baked_arms.set(choices).unwrap();
        let baked = crate::records_view::baked(
            p.regions.len(),
            p.baked_arms().iter().map(|(r, &i)| (r.0 as usize, i)),
        );
        let expected = p
            .nodes
            .iter()
            .map(|node| {
                if !p.baked_site(&node) {
                    return None;
                }
                let css = node
                    .bindings
                    .iter()
                    .map(|b| p.binding(b))
                    .filter(|b| b.kind == exact_plan::BindingKind::Style)
                    .filter_map(|b| StyleId::from_bit(b.id.into()))
                    .filter(|&id| crate::provenance::site_css(id))
                    .map(|id| (id.name(), crate::projection::styles::css_name(id)))
                    .collect::<BTreeMap<_, _>>();
                Some(serde_json::to_string(&css).unwrap())
            })
            .collect::<Vec<_>>();
        cases.push(json!([
            "plan",
            view.nodes,
            view.regions,
            view.arms,
            view.bindings,
            baked,
            exact_plan::BindingKind::Style as u32,
            styles,
            expected
        ]));
    }
}
