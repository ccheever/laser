    let scene=&held.scene;
    let h=&scene.header;
    let header=[h.session,h.revision,h.base,h.tables,h.schema.into(),h.generation.into(),h.whole.into(),h.roots.into()];
    let mut ids=vec![0;held.shot.rows[5] as usize];
    assert!(snapshot::k::apple_snapshot_view(&held.state.get(),held.shot.rows.as_ptr() as u64,
        &header,&held.shot.rows,&mut ids).unwrap());
    let mut offsets=vec![0;ids.len()*3];
    assert_eq!(snapshot::k::apple_snapshot_offsets(slice::from_raw_parts(bytes,len),&ids,&mut offsets).unwrap(),0,"fixture offsets");
    let ranks:Vec<_>=held.shot.rows[8..].chunks_exact(8).map(|row|
        scene.row::<exact_scene::PaintOrder>(row[0]).map_or(0,|v|v.0.rank)).collect();
    let mut paint=vec![0;ids.len()];
    assert!(snapshot::k::apple_snapshot_paint(&held.shot.rows,&ranks,
        &mut vec![0;held.shot.rows.len()],&mut paint).unwrap());
    let mut path=vec![0;ids.len()];
    let inputs:Vec<_>=held.shot.rows[8..].chunks_exact(8).flat_map(|row| {
        let id=row[0];
        let c=scene.row::<exact_scene::ClipRect>(id);
        let clip=c.map(|v|v.0).unwrap_or_default();
        let sl=scene.row::<exact_scene::Slop>(id).map(|v|v.0).unwrap_or_default();
        let blocked=snapshot::k::apple_snapshot_inert(&held.shot.rows,&held.visible,id).unwrap();
        #[cfg(exact_native)]
        let blocked=blocked || scene.row::<exact_scene::Effect>(id).is_some_and(|(e,_)|e.interactive==0);
        [blocked as u32,c.is_some() as u32,clip.x.to_bits(),clip.y.to_bits(),
         clip.width.to_bits(),clip.height.to_bits(),sl.left.to_bits(),sl.top.to_bits(),
         sl.right.to_bits(),sl.bottom.to_bits()]
    }).collect();
