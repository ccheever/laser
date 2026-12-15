// Convert compact plan ids to biased indices for K. Preserve source order.
fn list_rows(plan: &Plan) -> (u32, Vec<u8>, Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>) {
    use exact_kernel_style::NodeType;
    let flags = (!plan.component_uses.is_empty() as u32)
        | ((!plan.resource_pages.is_empty() as u32) << 1)
        | ((crate::bindings::graph_controls(plan) as u32) << 2)
        | ((crate::mode::retained(plan) as u32) << 3);
    let kinds = plan
        .slots
        .iter()
        .map(|s| plan.type_(s.ty).kind as u8)
        .collect();
    let owned = plan.slots.iter().map(|s| s.owner.is_some() as u8).collect();
    let mut nodes = Vec::new();
    let mut bindings = Vec::new();
    for n in plan.nodes.iter() {
        nodes.extend([
            n.parent.map_or(0, |p| p.0 + 1),
            n.arm.map_or(0, |a| a.0 + 1),
            if n.node_type == NodeType::View as u8 {
                1
            } else if n.node_type == NodeType::Text as u8 {
                2
            } else {
                0
            },
            n.handlers.len,
            (bindings.len() / 2).try_into().unwrap(),
            n.bindings.len,
        ]);
        for id in n.bindings.iter() {
            let code = plan.binding(id).expr;
            bindings.extend([code.offset, code.len]);
        }
    }
    let regions = plan
        .regions
        .iter()
        .flat_map(|r| {
            [
                (r.kind == exact_plan::RegionKind::Each) as u32,
                r.parent.map_or(0, |p| p.0 + 1),
                r.arm.map_or(0, |a| a.0 + 1),
                r.arms.iter().next().map_or(0, |a| a.0 + 1),
                r.subject.offset,
                r.subject.len,
                r.key.offset,
                r.key.len,
            ]
        })
        .collect();
    (flags, kinds, owned, nodes, regions, bindings)
}
