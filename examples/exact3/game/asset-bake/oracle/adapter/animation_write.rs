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
