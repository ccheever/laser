// Navigation has one transition: `nav = push(nav, url)`. A link supplies its href.
// Adapter: facts/snapshot.lsrk decides from the plan's rows.
pub(crate) fn navigation(plan: &Plan, site: NodesId, anchor: bool) -> bool {
    let t = crate::facts_k::navigation(plan);
    let router = plan.router.map_or(u32::MAX, |r| r.0);
    let got = web_facts_k::web_snapshot_navigation(
        site.0, anchor, router, &t.nodes, &t.handlers, &t.bindings, &t.args, &t.actions, &t.inputs, &plan.code,
    );
    match crate::facts_k::answer("web_snapshot_navigation", got) {
        0 => false,
        1 => true,
        n => panic!("snapshot navigation tables are well formed, got {n}"),
    }
}
