    let items:Vec<_>=scene.rows::<exact_scene::Reorder>().values().collect();
    let mut pending=k::AppleRequest::default();
    loop {
        let ticket=k::apple_snapshot_next(&pending,items.len().try_into().unwrap()).unwrap();
        if ticket == -1 { return; }
        assert!(ticket>0);
        let (row,text)=items[ticket as usize-1];
        let shot=&(*raw.cast::<Held>()).shot;
        let input=[row.node,row.role,row.parent_list,row.row_node,row.flags,row.index,row.id_len,row.first_y.to_bits(),0];
        let mut dst=[0;9];
        assert!(k::apple_snapshot_visit(&shot.rows,&shot.geom,&input,false,&mut dst).unwrap());
        let mut value=k::AppleReorderRow::default();
        let mut payload=vec![0;text.len()];
        assert!(k::apple_snapshot_visit_reorders(&mut pending,scene.header.session,scene.header.generation.into(),
            ticket as u64,&dst,text.as_bytes(),&mut value,&mut payload).unwrap());
        let out=ExactReorderRow{node:value.node,role:value.role,parent_list:value.parent_list,row_node:value.row_node,
            flags:value.flags,index:value.index,id_len:value.id_len,row_y:f32::from_bits(value.row_y),
            row_height:f32::from_bits(value.row_height)};
        emit(ctx,&out,payload.as_ptr().add(pending.start as usize),pending.len as usize);
        let reply=k::AppleCompletion{operation:pending.operation,session:pending.session,generation:pending.generation,
            ticket:pending.ticket,..Default::default()};
        assert!(k::apple_snapshot_finish(&mut pending,&reply).unwrap());
    }
