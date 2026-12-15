// URL input analysis is supplied by routespec. Pack immutable parent
// links and per-code dependency facts for the K ancestor walk.
fn query_independent(plan: &Plan) -> bool {
    let mut nodes = vec![];
    let mut arms = vec![];
    let reads = |code| crate::url_inputs::reads(plan, code, false).is_some();
    for node in plan.nodes.iter() {
        let head = node.node_type == exact_kernel_style::NodeType::Head as u8;
        let query = head && node.bindings.iter().any(|b| reads(plan.binding(b).expr));
        nodes.extend([
            node.parent.map_or(0, |p| p.0 + 1),
            node.arm.map_or(0, |a| a.0 + 1),
            u32::from(head) | (u32::from(query) << 1),
        ]);
    }
    for arm in plan.arms.iter() {
        let r = plan.region(arm.region);
        arms.extend([
            r.arm.map_or(0, |a| a.0 + 1),
            u32::from(reads(r.subject)) | (u32::from(reads(r.key)) << 1),
        ]);
    }
    match k::web_pages_query_free(
        !plan.resources.is_empty(),
        !plan.mutations.is_empty(),
        &nodes,
        &arms,
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        _ => panic!("invalid ancestor facts"),
    }
}
