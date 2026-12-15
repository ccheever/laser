    let identity=schema.registration.load_hook.as_ref().map(|m|m.definition()).filter(|m|
        crate::ks::gc_saves_target(&path_ids(m),p.identity.logic,p.identity.content,false).unwrap()!=0
    ).map_or(p.identity,|m|m.current);
    let identity=if fault==11 {p.identity} else {identity};
    let mut args_shape=Writer::new();
    args.now.encode(&mut args_shape);
    let mut shapes=Writer::new();
    let mut values=Writer::new();
    let mut descriptors=Vec::new();
    for (id,shape,digest,bytes) in columns.iter().chain(&resources) {
        descriptors.extend([*id,u64::from(shape.is_none()),digest.unwrap_or_default()]);
        if let Some(shape)=shape {
            shapes.section(|w|shape.encode(w));
            values.bytes(bytes);
        }
    }
    let mut input=Writer::new();
    pending.write(&moves,&anchors,&mut input);
    let mut caps=Writer::new();
    for (name,bytes) in &p.capabilities {
        caps.str(name);
        caps.bytes(bytes);
    }
    let mut tags=vec![0;descriptors.len()/3];
    let mut dst=vec![0;bytes.len()+256];
    loop {
        let r=crate::ks::gc_saves_write(identity.logic,identity.content,p.hz,p.tick,p.seed,
            args_shape.as_bytes(),&arguments,&sealed,p.allocator,super::save_count(columns.len()),&descriptors,
            shapes.as_bytes(),values.as_bytes(),&[],false,false,true,input.as_bytes(),
            p.messages,p.cues,p.digest,caps.as_bytes(),&mut tags,&mut dst).unwrap();
        if r.status==3 {
            dst.resize(dst.len()*2,0);
            continue;
        }
        assert_eq!(r.status,0);
        dst.truncate(r.length as usize);
        report.publish(output);
        return Ok(dst);
    }
