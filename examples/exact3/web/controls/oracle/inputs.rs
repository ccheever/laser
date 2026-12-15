fn inputs(plan: &Plan) -> (u8, Vec<u32>) {
    let doc = crate::projection::nodes::turns(plan) as u8
        | (plan.router.is_some() as u8) << 1
        | (admission::for_plan(plan).interactive as u8) << 2;
    let rows = plan
        .nodes
        .iter()
        .enumerate()
        .map(|(site, n)| {
            if !crate::regions::included(plan, n.parent, n.arm) {
                return 0;
            }
            let node = if n.node_type == NodeType::TextInput as u8 {
                1
            } else if n.node_type == NodeType::Control as u8 {
                2
            } else {
                0
            };
            let name = (node == 2)
                .then(|| props::literal(plan, site, PropId::Type))
                .flatten();
            let kind = kind_code(node, name.as_deref().unwrap_or(""));
            if node == 0 {
                return 16;
            }
            kind | 16
                | (bound_value(plan, &n) as u32) << 5
                | (reads_control(plan, &n) as u32) << 6
                | (n.handlers.iter().any(|id| plan.handler(id).event == Change) as u32) << 7
                | ((node == 1 && editable(plan, site)) as u32) << 8
                | (readonly(plan, site, &n) as u32) << 9
                | ((!n.handlers.is_empty()) as u32) << 10
        })
        .collect();
    (doc, rows)
}
