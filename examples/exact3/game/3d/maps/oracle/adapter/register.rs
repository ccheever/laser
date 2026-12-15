    let sockets = SOCKETS;
    let select=g3_native::g3_model_draw_begin(s.registered,MOVING,SELECTION,sockets).unwrap();
    assert_ne!(select,u32::MAX,"M-owner: give a catalogue to one lit producer");
    s.registered=true;
    match select {1=>r.shader_part(3,&[]),2=>r.shader_part(3,&[1]),_=>{}}
    let mut placeholder=[0;128]; assert!(g3_native::g3_map_placeholder(&mut placeholder).unwrap());
    assert_eq!(r.payload_record(&placeholder).index(),1);
    SHAPES
    for m in &mut s.models {
        let q=g3_native::g3_model_draw_capacity(m.entry.size[0],m.entry.size[1],m.kinds.len() as u32).unwrap();
        assert_eq!(q.op,1);
        m.geometry=Some(r.geometry_capacity(&LAYOUT,q.first,q.count));
        m.payloads=(0..q.target).map(|_|r.payload_record(&placeholder)).collect();
    }
    let mut v=[0;216];
    let mut ix=vec![0;72];
    assert!(g3_native::g3_model_draw_cube(&mut v,&mut ix).unwrap());
    a.placeholder=Some(r.geometry(&LAYOUT,v.into_iter().flat_map(u32::to_le_bytes).collect(),Some(ix)));
    register_pools(&s.layers,&s.encodings,&mut a.pixels,solids.anisotropy,r);
    MOTION
    let shadows=solids.shadows.is_some();
    let mut at=[0;6];
    assert!(g3_native::g3_model_draw_table(shadows,&mut at).unwrap());
    a.at=std::array::from_fn(|i|std::array::from_fn(|j|at[3*i+j] as usize));
    for step in 0.. {
        let q=g3_native::g3_model_draw_register(shadows,sockets,step).unwrap();
        if q.op==0 {break}
        let entry=["","lit_opaque","lit_cutout","lit_blended","lit_opaque_sun","lit_cutout_sun","lit_blended_sun"][q.first as usize];
        let mut p=if q.first==0 {solids.depth(q.target as usize)} else {solids.colour(q.target as usize,entry)};
        if q.op!=3 {
            p.vertex=["","model_vertex","model_missing_vertex"][q.op as usize].into();
            p.layout=LAYOUT.to_vec();
        }
        if q.count&4!=0 {p=p.blend(Blend::Alpha)}
        if q.count&8!=0 {p=p.depth_write(false)}
        if q.count&16!=0 {p=p.back_to_front()}
        if q.count&1!=0 {
            let (shadows,parts)=solids.shadows.unwrap();
            p=(parts.read)(p,&shadows);
        }
        if q.count&2!=0 {p=p.depth_bias(crate::cascade::BIAS.0,crate::cascade::BIAS.1)}
        let target=if q.op==1 {&mut a.pipelines} else {&mut a.missing};
        target.push(pipeline(p));
    }
}
