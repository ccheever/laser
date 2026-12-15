    let mut names=vec![];
    let mut rows=vec![];
    for node in &rig{
        let p=node.rest;
        rows.extend([node.parent,node.source,node.name.len()as u32]);
        rows.extend([p.translation.x,p.translation.y,p.translation.z,p.rotation.x,p.rotation.y,p.rotation.z,p.rotation.w,
            p.scale.x,p.scale.y,p.scale.z].map(f32::to_bits));
        names.extend(node.name.as_bytes());
    }
    let (mut clips,mut curves,mut keys)=(vec![],vec![],vec![]);
    for a in &animations{
        clips.extend([a.name.len()as u32,a.length,a.curves.len()as u32]);
        names.extend(a.name.as_bytes());
        for curve in &a.curves{
            curves.push(curve.len()as u32);
            for k in curve{
                keys.extend([k.tick,k.interpolation]);
                for v in [k.value,k.out,k.into]{keys.extend(v.map(f32::to_bits));}
            }
        }
    }
    let mut dst=Vec::new();
    let mut need=[0u32];
    loop {
        let c=ab_bridge::ga_write_animation(&baked.record,&rows,&palette,&clips,&bindings,&weights,&curves,&keys,&names,&mut dst,&mut need).unwrap();
        if c!=0{
            return Err(no("A-model-record","model",&format!("E{c:04}")));
        }
        if !dst.is_empty(){break;}
        dst.resize(need[0]as usize,0);
    }
    baked.record=dst;
