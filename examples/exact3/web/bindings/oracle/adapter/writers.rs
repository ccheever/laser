// Preserve plan iteration order and raw code coordinates. K decides
// membership, delivery, action relevance and store grouping.
fn writer_loans(plan: &Plan) -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
    let slots = plan
        .slots
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (plan.type_(s.ty).kind == TypeKind::Number) as u8
                | ((super::fixed_slot(plan, i as u32) as u8) << 1)
        })
        .collect();
    let delivered = plan.mutations.iter().map(|m| m.slot.0).collect();
    let bindings = plan
        .bindings
        .iter()
        .flat_map(|b| [super::length(&b) as u32, b.expr.offset, b.expr.len])
        .collect();
    let mut actions = Vec::new();
    let mut writes = Vec::new();
    for a in plan.actions.iter() {
        writes.extend(a.writes.iter().map(|id| plan.write(id).slot.0));
        actions.extend([a.body.offset, a.body.len, writes.len().try_into().unwrap()]);
    }
    (slots, delivered, bindings, actions, writes)
}
