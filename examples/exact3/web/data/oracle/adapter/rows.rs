// Flatten the immutable plan view. No references cross the ABI.
fn entry_rows(plan: &Plan) -> [Vec<u32>; 7] {
    let sources = plan.sources.iter().filter(|s| app_source(plan, plan.str(s.name)))
        .map(|s| s.name.0).collect();
    let view = web_plan::Plan::new(plan);
    let mut inputs = Vec::new();
    let mut resources = Vec::new();
    for (i, row) in plan.resources.iter().enumerate() {
        let start = inputs.len() as u32 / 2;
        for body in active::resource_inputs(&view, row) {
            inputs.extend([body.offset, body.len]);
        }
        let flags = u32::from(!fixed_lifetime(row)) |
            (u32::from(plan.pagination(exact_plan::ResourcesId(i as u32)).is_some()) << 1);
        resources.extend([if app_source(plan,plan.str(row.source)) {row.source.0} else {u32::MAX},
            flags, row.placeholder.map_or(u32::MAX, |p|p.0), start, inputs.len() as u32/2-start]);
    }
    let slots = plan.slots.iter().enumerate().flat_map(|(i,s)| [
        u32::from(s.persist) | (u32::from(s.owner.is_some())<<1) | (u32::from(s.late)<<2)
        | (u32::from(plan.router==Some(exact_plan::SlotsId(i as u32)))<<3),
        s.init.offset, s.init.len]).collect();
    let derives = plan.derives.iter().flat_map(|d| [u32::from(d.owner.is_some()),d.body.offset,d.body.len]).collect();
    let mutations = plan.mutations.iter().map(|m|m.slot.0).collect();
    let refresh = plan.mutation_refreshes.iter().map(|m|m.resource.0).collect();
    [sources, resources, inputs, slots, derives, mutations, refresh]
}
