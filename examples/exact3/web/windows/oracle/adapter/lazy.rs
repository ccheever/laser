pub(super) fn classify(
    plan: &Plan,
    arm: exact_plan::ArmsId,
    root: u32,
    region: &exact_plan::RegionsRow,
    index: &super::WindowIndex,
    walk: &[u32],
    mask: u32,
) -> u32 {
    use crate::windows_k as k;
    let pages = paged(plan, region.subject, &index.derives);
    let scope = index.scope(plan, region.key, 0);
    let owners = plan
        .slots
        .iter()
        .map(|s| s.owner.map_or(0, |i| i.0 + 1))
        .collect::<Vec<_>>();
    let v = index.view;
    let result = k::web_window_view_lazy(
        &v.nodes,
        &v.regions,
        &v.arms,
        &v.bindings,
        &v.handlers,
        &index.inputs,
        &index.regions,
        walk,
        &owners,
        scope,
        arm.0,
        root,
        mask,
        pages,
        plan.code(region.key),
        &mut vec![0; v.arms.len()],
        &mut vec![0; 1 + walk.len() / 2],
    )
    .unwrap();
    k::observed("classify");
    result.try_into().unwrap()
}
pub(super) fn lazy_parent(plan: &Plan, parent: Option<NodesId>, outlet: bool) -> Option<Window> {
    let p = parent?;
    use crate::windows_k::web_window_lazy_parent;
    // Preserve the source's short circuit before demanding the pitch cache.
    let blocked = outlet && shell(plan, p);
    if !web_window_lazy_parent(true, outlet, blocked, true).unwrap() {
        return None;
    }
    let w = super::pitch(plan, p)?;
    web_window_lazy_parent(true, outlet, blocked, w.lazy)
        .unwrap()
        .then_some(w)
}
fn shell(plan: &Plan, id: NodesId) -> bool {
    use crate::shared_plan_view::{baked, view};
    let v = view(plan);
    let n = plan.regions.len();
    let bake = baked(
        n,
        plan.baked_arms()
            .iter()
            .map(|(id, &a)| (id.0 as usize, a as usize)),
    );
    let selected = (0..n)
        .map(|i| {
            plan.route_arm(i as u32)
                .map_or(u32::MAX, |a| a.try_into().unwrap())
        })
        .collect::<Vec<_>>();
    let components = (0..n)
        .map(|i| u8::from(plan.is_component_region(exact_plan::RegionsId(i as u32))))
        .collect::<Vec<_>>();
    let result = crate::windows_k::web_resource_navigation_shell(
        id.0,
        &v.nodes,
        &v.regions,
        &v.arms,
        &v.bindings,
        &v.handlers,
        &v.actions,
        &bake,
        &selected,
        &components,
    )
    .unwrap();
    crate::windows_k::observed("navigation_shell");
    match result {
        0 => false,
        1 => true,
        other => panic!("invalid shell {other}"),
    }
}
