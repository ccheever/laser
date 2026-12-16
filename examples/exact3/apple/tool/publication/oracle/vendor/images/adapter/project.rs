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
    for row in images {
        let id = u64::from(row.node);
        sides.images.insert(id, (scene::ImageSource::new(row.node, row.kind),row.source.clone()));
        let ink=k::aim_tint(row.kind,row.tint_role.unwrap_or(0).into()).unwrap();
        let tint=row.tint.as_slice().as_flattened();
        let palette=row.palette.as_deref().unwrap_or_default().as_flattened();
        let mut w=[0;18];
        match k::scene_for_image(row.node,row.fit,row.extend,tint,ink,row.symbol_rendering,palette,&mut w).unwrap() {
            0=>continue,
            1=>{},
            _=>unreachable!("invalid typed image style"),
        }
        let style=scene::ImageStyle {
            node:w[0],fit:w[1],extend:w[2],tint:w[3],light:w[4],dark:w[5],
            symbol_ink:w[6],symbol_rendering:w[7],palette_count:w[8],
            palette_1_light:w[9],palette_1_dark:w[10],palette_1_role:w[11],
            palette_2_light:w[12],palette_2_dark:w[13],palette_2_role:w[14],
            palette_3_light:w[15],palette_3_dark:w[16],palette_3_role:w[17],
        };
        sides.imagery.insert(id,(style,String::new()));
    }
