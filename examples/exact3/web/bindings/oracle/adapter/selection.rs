fn selection_ops(plan: &Plan, controls: bool) -> (u32, Vec<u32>, Vec<u32>, Vec<u32>) {
    let flags = plan.facts.route_arms.is_some() as u32
        | ((crate::derive::needs_transaction(plan) as u32) << 1)
        | ((controls as u32) << 2);
    let ops = crate::active::walk(plan, crate::regions::codes(plan))
        .iter()
        .flat_map(|i| [i.op as u32, i.args[0] as u32])
        .collect();
    let mut reads = Vec::new();
    let mut derives = Vec::new();
    for d in &plan.derives {
        let bits = d.owner.is_some() as u32
            | ((d.unsettled as u32) << 1)
            | ((crate::resource::guarded(plan, Some(d.body)) as u32) << 2)
            | ((crate::derive::string_checks(plan, d.body) as u32) << 3);
        let start = reads.len();
        reads.extend(crate::active::access(plan, d.body, Opcode::LoadSlot));
        derives.extend([
            bits,
            start.try_into().unwrap(),
            (reads.len() - start).try_into().unwrap(),
        ])
    }
    (flags, ops, derives, reads)
}

fn selection_regions(plan: &Plan) -> Vec<u32> {
    plan.regions
        .iter()
        .map(|r| {
            (r.kind == exact_plan::RegionKind::Each) as u32
                | ((crate::regions::included(plan, r.parent, r.arm) as u32) << 1)
        })
        .collect()
}
fn selection_controls(plan: &Plan) -> (u32, Vec<u32>) {
    let flags = ((crate::projection::nodes::discrete_control(plan) as u32) << 3)
        | ((crate::projection::nodes::controlled(plan) as u32) << 4);
    (
        flags,
        plan.slots
            .iter()
            .map(|s| s.owner.is_some() as u32)
            .collect(),
    )
}
fn selection_scope(plan: &Plan) -> u32 {
    ((plan.facts.cold_region.is_some() as u32) << 5)
        | ((crate::binding_elide::passive_lists(plan) as u32) << 6)
        | ((plan.facts.binding_graph.get() as u32) << 7)
        | ((crate::leaf_updates::flat_controls(plan) as u32) << 8)
        | (((!crate::leaf_updates::slots(plan).is_empty()) as u32) << 9)
}
fn region_value(plan: &Plan, region: &exact_plan::RegionsRow) -> [u32; 3] {
    use exact_plan::{RegionKind, Value};
    let kind = match region.kind {
        RegionKind::When => 0,
        RegionKind::Each => 1,
        RegionKind::Match => 2,
    };
    let (tag, payload) = match crate::expr::constant(plan, region.subject, &Scope::default()) {
        Some(Value::Bool(b)) => (1, b as u32),
        Some(Value::List(v)) => (2, v.len().try_into().unwrap()),
        Some(Value::Option(v)) => (3, v.is_some() as u32),
        _ => (0, 0),
    };
    [kind, tag, payload]
}
