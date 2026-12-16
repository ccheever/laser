    let ready=match prepared {
        Some(state)=>crate::ks::gc_saves_finish(&state,hook).unwrap(),
        None=>crate::ks::gc_saves_prepared(hook,request,0,0).unwrap(),
    };
    assert_eq!(ready.stage,3);
    let identity=Identity{logic:ready.logic,content:ready.content};
    let mut args_shape=Writer::new();
    args.now.encode(&mut args_shape);
    let n=to.rows.len();
    let mut shapes=vec![0;to.types.as_bytes().len()+4*n];
    let mut values=vec![0;to.bodies.len()+4*n];
    let mut descriptors=vec![0;3*n];
    let packed=crate::ks::gc_saves_arrange(&to.rows,columns,to.types.as_bytes(),&to.bodies,
        &mut vec![0;2*n],&mut vec![0;2*n],&mut descriptors,&mut shapes,&mut values).unwrap();
    assert!(packed.ok);
    shapes.truncate(packed.shapes as usize);
    values.truncate(packed.values as usize);
    let mut input=Writer::new();
    pending.write(&moves,&anchors,&mut input);
    let mut caps=Writer::new();
    for (name,bytes) in &p.capabilities {
        caps.str(name);
        caps.bytes(bytes);
    }
    let mut tags=vec![0;descriptors.len()/3];
    let mut dst=vec![0;save_capacity(bytes.len().saturating_add(256))];
    loop {
        let r=crate::ks::gc_saves_write(identity.logic,identity.content,p.hz,p.tick,p.seed,
            args_shape.as_bytes(),&arguments,&sealed,p.allocator,columns,&descriptors,
            &shapes,&values,&[],false,false,true,input.as_bytes(),
            p.messages,p.cues,p.digest,caps.as_bytes(),&mut tags,&mut dst).unwrap();
        if r.status==3 {
            dst.resize(save_grow(dst.len(),0)?,0);
            continue;
        }
        assert_eq!(r.status,0);
        dst.truncate(r.length as usize);
        report.publish(output);
        return Ok(dst);
    }
