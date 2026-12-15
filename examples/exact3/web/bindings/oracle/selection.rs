fn probe_selection(out: &mut Vec<serde_json::Value>, raw: &exact_plan::Plan) {
    use serde_json::json;
    let plan = Plan::new(raw);
    let (flags, ops, derives, reads) = selection_ops(&plan, graph_controls(&plan));
    let (extra, owned) = selection_controls(&plan);
    let regions = selection_regions(&plan);
    for linked in [false, true] {
        plan.facts.binding_graph.set(linked);
        let (derive, graph) = selection(&plan);
        let scope = selection_scope(&plan);
        let bits = derive as u32
            + 2 * graph as u32
            + 4 * graph_controls(&plan) as u32
            + 8 * scoped(&plan) as u32;
        out.push(json!([
            18,
            flags | extra | scope,
            [ops, derives, reads, owned, regions],
            [],
            bits
        ]));
    }
    let dead = dead_length_arms(&plan);
    let constants = Plan::new(&plan);
    for r in &plan.regions {
        let [kind, tag, value] = region_value(&constants, r);
        for (i, a) in r.arms.iter().enumerate() {
            out.push(json!([19, kind, [tag, value], i, dead.contains(&a) as u32]));
        }
    }
}
