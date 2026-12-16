pub(crate) fn runtime(plan: &Plan, development: bool) -> String {
    let worlds = &plan.facts.worlds;
    let (data, ends) = crate::kw::table(
        worlds
            .bundles
            .iter()
            .flat_map(|(name, b)| [name.as_str(), b.url.as_str()]),
    );
    let metrics = plan.resources.iter().any(|row| {
        plan.str(row.source) == exact_plan_analysis::canvas_performance::SOURCE
            && resource(plan, &row)
    });
    let cursor = plan
        .view_nodes()
        .any(|(_, node)| worlds.admits(plan, &node) && press_cursor(plan, &node));
    crate::kw::text("world_runtime", |dst| {
        crate::kw::k::web_world_runtime(
            worlds.enabled().into(),
            metrics.into(),
            worlds.has_live_scale().into(),
            plan.facts.shortcuts.is_some().into(),
            development.into(),
            crate::commands::selected(plan).game_message.into(),
            cursor.into(),
            &data,
            &ends,
            dst,
        )
    })
}

pub(crate) fn wire(plan: &Plan, runtime: String) -> Result<String, String> {
    let result = crate::kw::attach(plan.facts.worlds.enabled(), runtime);
    crate::kw::observed("wire");
    result
}

pub(crate) fn cold_canvas_html(plan: &Plan, node: &NodesRow, site: usize, live: bool) -> String {
    let w = &plan.facts.worlds;
    let name = w.surface_name(plan, node);
    let options = w.options.get(&site).map_or("", String::as_str);
    crate::kw::text("canvas", |dst| {
        crate::kw::k::web_world_cold_canvas_html(
            site.try_into().unwrap(),
            name.is_some().into(),
            live.into(),
            name.is_some_and(|n| w.bundles.contains_key(n)).into(),
            press_cursor(plan, node).into(),
            name.unwrap_or_default().as_bytes(),
            options.as_bytes(),
            dst,
        )
    })
}

pub(crate) fn children(
    plan: &Plan,
    node: &NodesRow,
    site: usize,
    scope: &crate::expr::Scope,
    census: &mut crate::census::Census,
    children: String,
) -> String {
    let w = &plan.facts.worlds;
    let name = w.surface_name(plan, node);
    let scale = name
        .and_then(|_| w.scale(plan, node))
        .map(|code| census.expression(plan, code, scope, &format!("node:{site}")))
        .unwrap_or_default();
    crate::kw::text("children", |dst| {
        crate::kw::k::web_world_children(
            site.try_into().unwrap(),
            name.is_some().into(),
            name.is_some_and(|n| w.bundles.contains_key(n)).into(),
            press_cursor(plan, node).into(),
            name.unwrap_or_default().as_bytes(),
            w.options.get(&site).map_or("", String::as_str).as_bytes(),
            scale.as_bytes(),
            children.as_bytes(),
            dst,
        )
    })
}
