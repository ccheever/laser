    let sides=json!(scene.tables().sides).to_string();
    let dst=if capacity==0 { &mut [][..] } else {
        slice::from_raw_parts_mut(out,capacity.min(u32::MAX as usize))
    };
    let n=probes.len();
    usize::try_from(snapshot::k::apple_snapshot_render(&held.state.get(),held.shot.rows.as_ptr() as u64,
        &header,&held.shot.rows,&held.shot.geom,&held.visible,&probes,&text,
        slice::from_raw_parts(bytes,len),sides.as_bytes(),&mut vec![0;n],&mut vec![0;11*n],
        &mut vec![0;n],&mut vec![0;10*n],&mut vec![0;3*n],&mut vec![0;held.shot.rows.len()],
        &mut vec![0;n],&mut vec![0;n],dst).unwrap()).unwrap()
