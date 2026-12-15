pub(crate) fn active_surface_runtime(plan: &Plan) -> bool {
    let f = &plan.facts;
    crate::kw::k::web_active_surface_runtime(
        f.worlds.enabled().into(),
        f.modules.enabled().into(),
        f.motion.enabled().into(),
        f.media.enabled().into(),
        f.app_module.enabled().into(),
    )
    .unwrap()
}
pub(crate) fn resource(plan: &Plan, row: &ResourcesRow) -> bool {
    let w = &plan.facts.worlds;
    let name = exact_plan_analysis::surface_record::surface_name(plan, row);
    crate::kw::k::web_world_resource(
        w.enabled(),
        name.is_some(),
        name.is_some_and(|n| w.contains(n)),
        name.is_some_and(|n| w.bundles.contains_key(n)),
        plan.str(row.source).as_bytes(),
    )
    .unwrap()
}
