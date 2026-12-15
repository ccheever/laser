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
    b
}
