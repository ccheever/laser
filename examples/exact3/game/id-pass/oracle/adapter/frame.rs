    use laser_k as k;
    scene.validate()?;
    let ctx=k::IdpScene{width:scene.width,height:scene.height,base:base_handle,generation,readback:readback_id};
    let limit=||IdError::InvalidGeometry("scene exceeds the K slice limit");
    let items=u32::try_from(scene.items.len()).map_err(|_|limit())?;
    let capacity=k::idp_scene_credit(items).unwrap();
    if capacity==0 {return Err(limit());}
    let mut ops=vec![0;capacity as usize];
    let mut handles=[0;11];
    let supplied=baked_shader.is_some();
    let initial=k::idp_frame_begin(base_handle,cfg!(exact_baked_shaders),supplied,&mut ops,&mut handles).unwrap();
    if initial.status==1 {crate::encoding::value(k::idp_scene_error(10,0).unwrap(),"",&[])?;}
    let mut meshes=Vec::with_capacity(scene.items.len());
    for item in &scene.items {
        meshes.push(k::IdpMesh{
            vertices:item.vertices.len().try_into().map_err(|_|limit())?,
            indices:item.indices.len().try_into().map_err(|_|limit())?,
            alpha:item.alpha_mask.as_ref().map_or(0,|m|m.alpha.len()).try_into().map_err(|_|limit())?,
            ..Default::default()
        });
    }
    let s=k::idp_layout(&initial,&mut meshes,&mut ops).unwrap();
    let credit=k::idp_wire_credit(&s).unwrap();
    if s.status!=0 || credit==0 {return Err(limit());}
    let mut bytes=vec![0;s.offset as usize];
    k::idp_header(&mut bytes,supplied).unwrap();
    let mut rows=vec![0;k::idp_upload_credit(s.prepared).unwrap() as usize];
    for (slot,row) in meshes[..s.prepared as usize].iter().enumerate() {
        let item=&scene.items[row.source as usize];
        let (v,mask,alpha)=arguments(item);
        let matrix=item.mvp.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
        let vertices=v.into_iter().map(f32::to_bits).collect::<Vec<_>>();
        let end=k::idp_stage(&mut rows,&mut bytes,slot as u32,row.at,&row.draw,&matrix,&vertices,
            &item.indices,item.id,mask,alpha).unwrap();
        assert_eq!(end,row.end);
    }
    let mut wire=vec![0;credit as usize];
    let key=baked_shader.as_ref().map_or(&[][..],|key|key.0.as_slice());
    let used=k::idp_scene_wire(&ctx,&s,&ops,key,&bytes,&rows,&mut wire).unwrap();
    Ok(exact_gpu_device::decode(&wire[..used as usize]).expect("K scene wire"))
