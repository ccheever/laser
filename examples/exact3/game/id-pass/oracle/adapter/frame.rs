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
    let mut s=k::idp_frame_begin(base_handle,cfg!(exact_baked_shaders),supplied,&mut ops,&mut handles).unwrap();
    if s.status==1 {crate::encoding::value(k::idp_scene_error(10,0).unwrap(),"",&[])?;}
    let mut bytes=vec![0;s.offset as usize];
    k::idp_header(&mut bytes,supplied).unwrap();
    let mut rows=vec![0;k::idp_upload_credit(items).unwrap() as usize];
    for item in &scene.items {
        let (v,mask,alpha)=arguments(item);
        let d=k::idp_draw(s.next,item.vertices.len().try_into().map_err(|_|limit())?,
            item.indices.len().try_into().map_err(|_|limit())?,item.alpha_mask.is_some()).unwrap();
        let next=k::idp_prepare(&s,&d,alpha.len().try_into().map_err(|_|limit())?,&mut ops).unwrap();
        if next.status!=0 {return Err(limit());}
        if next.prepared>s.prepared {
            bytes.resize(next.offset as usize,0);
            let matrix=item.mvp.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
            let vertices=v.into_iter().map(f32::to_bits).collect::<Vec<_>>();
            let end=k::idp_stage(&mut rows,&mut bytes,s.prepared,s.offset,&d,&matrix,&vertices,
                &item.indices,item.id,mask,alpha).unwrap();
            assert_eq!(end,next.offset);
        }
        s=next;
    }
    s=k::idp_finish(&s,&mut ops).unwrap();
    let credit=k::idp_wire_credit(&s).unwrap();
    if s.status!=0 || credit==0 {return Err(limit());}
    let mut wire=vec![0;credit as usize];
    let key=baked_shader.as_ref().map_or(&[][..],|key|key.0.as_slice());
    let used=k::idp_scene_wire(&ctx,&s,&ops,key,&bytes,&rows,&mut wire).unwrap();
    Ok(exact_gpu_device::decode(&wire[..used as usize]).expect("K scene wire"))
