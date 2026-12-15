    let mut sides = tables::project(core.sides)?;
    for (row, _) in sides.roles.values_mut() {
        row.role = k::aim_map(row.role, true).unwrap();
        let access = k::aim_accessible(accessible, row.state, row.value).unwrap();
        row.state = access as u32;
        row.value = (access >> 32) as u32;
    }
    let ids: Vec<_> = images.iter().map(|i| i.node).collect();
    let lazy: Vec<_> = images.iter().map(|i| i.lazy as u8).collect();
    let mut rows: Vec<_> = core
        .items
        .iter()
        .flat_map(|i| [i.node.node, i.node.kind, i.node.flags])
        .collect();
    assert!(k::aim_images(&ids, &lazy, &mut rows).unwrap());
    let mut items = Vec::with_capacity(core.items.len());
    for (item, words) in core.items.into_iter().zip(rows.chunks_exact(3)) {
        let mut node = tables::node(item.node)?;
        node.kind = words[1];
        node.flags = words[2];
        items.push(scene::Item {
            node,
            children: item.children,
        });
    }
