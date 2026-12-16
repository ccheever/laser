pub(crate) fn probe(builder: &TreeBuilder<'_>) -> Vec<u8> {
    let mut b = Vec::new();
    for v in &builder.each_by_parent {
        b.extend(v.map_or(!0, |x| x.0).to_le_bytes());
    }
    let mut rows: Vec<_> = builder
        .children_by_parent
        .iter()
        .map(|((parent, arm), items)| (parent.map_or(!0, |x| x.0), arm.map_or(!0, |x| x.0), items))
        .collect();
    rows.sort_by_key(|r| (r.0, r.1));
    for (p, a, items) in rows {
        for item in items {
            let (kind, id) = match item {
                ChildItem::Node(id) => (0, id.0),
                ChildItem::Region(id) => (1, id.0),
                ChildItem::Use(id) => (2, id.0),
                ChildItem::Slot(id) => (3, *id),
            };
            for v in [p, a, kind, id] {
                b.extend(v.to_le_bytes())
            }
        }
    }
    let mut owned: Vec<_> = builder
        .slots_by_owner
        .iter()
        .flat_map(|(arm, slots)| slots.iter().map(move |id| (arm.0, id.0)))
        .collect();
    owned.sort_by_key(|x| x.1);
    for (a, id) in owned {
        b.extend(a.to_le_bytes());
        b.extend(id.to_le_bytes())
    }
    members(builder, &b);
    b
}

fn members(builder: &TreeBuilder<'_>, index: &[u8]) {
    let plan = builder.plan;
    let items = plan.nodes.len()
        + plan.regions.len()
        + plan.component_uses.len()
        + plan.component_slots.len();
    let emit = |op: u32, p: u32, a: u32, wanted: Vec<u32>| {
        let mut input: Vec<_> = [op, p, a, plan.nodes.len() as u32, items as u32]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        input.extend(index);
        let answer: Vec<_> = wanted.into_iter().flat_map(u32::to_le_bytes).collect();
        crate::vector("members", &input, &answer);
    };
    for (parent, arm) in [(None, None), (Some(NodesId(!0 - 1)), None)]
        .into_iter()
        .chain(plan.nodes.iter().map(|n| (n.parent, n.arm)))
        .chain(plan.regions.iter().map(|r| (r.parent, r.arm)))
    {
        let mut wanted = vec![];
        for item in builder
            .children_by_parent
            .get(&(parent, arm))
            .into_iter()
            .flatten()
        {
            wanted.extend(match item {
                ChildItem::Node(id) => [0, id.0],
                ChildItem::Region(id) => [1, id.0],
                ChildItem::Use(id) => [2, id.0],
                ChildItem::Slot(id) => [3, *id],
            });
        }
        emit(
            0,
            parent.map_or(!0, |x| x.0),
            arm.map_or(!0, |x| x.0),
            wanted,
        );
    }
    for arm in std::iter::once(ArmsId(0)).chain(plan.slots.iter().filter_map(|s| s.owner)) {
        let wanted = builder
            .slots_by_owner
            .get(&arm)
            .into_iter()
            .flatten()
            .map(|s| s.0)
            .collect();
        emit(1, !0, arm.0, wanted);
    }
    for (i, each) in builder
        .each_by_parent
        .iter()
        .chain(std::iter::once(&None))
        .enumerate()
    {
        emit(2, i as u32, !0, each.iter().map(|id| id.0).collect());
    }
}

pub(super) fn probe_issue(plan:&Plan,eval:&BakeEval,count:u32)->u32{
    let mut builder=TreeBuilder::new(plan,eval);
    for _ in 0..count{builder.alloc();}
    builder.alloc()
}
