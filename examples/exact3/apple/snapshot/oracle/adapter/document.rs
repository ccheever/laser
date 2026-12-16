    let mut text=Vec::new();
    let mut info=Vec::new();
    for &id in &ids {
        let n=&scene.item(id).unwrap().node;
        info.extend([n.kind,n.children_offset,n.children_count]);
        let mut lend=|s:&str|{
            info.extend([u32::try_from(text.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
            text.extend_from_slice(s.as_bytes());
        };
        lend(&scene.name(n.node).unwrap());
        lend(scene.row::<exact_scene::Text>(n.node).map_or("",|v|v.1.as_str()));
        lend(scene.role(n.node).unwrap().name());
        lend(scene.tier(n.node,Host::Uikit).unwrap().name());
    }
    let sides=json!(scene.tables().sides).to_string();
    let dst=if capacity==0 { &mut [][..] } else {
        slice::from_raw_parts_mut(out,capacity.min(u32::MAX as usize))
    };
    usize::try_from(snapshot::k::apple_snapshot_document(&header,&held.shot.rows,&held.shot.geom,
        &held.visible,&ids,&info,&text,&offsets,&paint,&inputs,sides.as_bytes(),&mut path,dst).unwrap()).unwrap()
