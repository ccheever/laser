{
    // Convert the immutable snapshot and plan. All membership, sorting,
    // code selection and handler ordering take place in K.
    let mut sites = Vec::new();
    let mut steps = Vec::new();
    for (_, site, path) in runner.view_sites_all() {
        sites.push(site.0);
        for step in path {
            steps.extend(match step {
                SsrInstanceStep::Row { region, .. } => [0, u64::from(region.0), 0],
                SsrInstanceStep::Arm { region, arm: Some(i) } => [1, u64::from(region.0), i as u64],
                SsrInstanceStep::Arm { region, arm: None } => [2, u64::from(region.0), 0],
            });
        }
    }
    for &(region, idx, _) in runner.active_regions() {
        steps.extend([3, u64::from(region.0), idx as u64]);
    }
    let view=projection_plan_view::view(plan);
    let code=projection_plan_view::code(plan);
    let words=web_projection_adapter::painted(
        &sites, &steps, &view.nodes, &view.regions, &view.arms,
        &view.bindings, &view.handlers, &view.actions, &plan.code,
        &code.derives, &code.args, &code.init, &code.pages, &code.resources,
    ).expect("K refused a settled viewport");
    let (spans, selected) = words[2..].split_at(2 * words[0] as usize);
    assert_eq!(selected.len(), words[1] as usize);
    let codes: Vec<_> = spans.chunks_exact(2)
        .map(|p| exact_plan::Code { offset: p[0], len: p[1] }).collect();
    let handlers: Vec<_> = selected.iter().copied().map(exact_plan::HandlersId).collect();
    (codes, handlers)
}
