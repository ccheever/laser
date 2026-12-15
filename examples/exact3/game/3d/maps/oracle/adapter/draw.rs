    let s=a.assets.0.borrow();
    let mut delta=g3_native::g3_model_work_new().unwrap();
    let mut h=[0u32;26];
    h[1]=u32::from(role==Role::Color);
    h[2]=at[0] as u32;
    h[3]=at[1] as u32;
    h[4]=MOVING;
    h[5]=ATLAS;
    h[6]=SOCKETS;
    h[7]=solids.shadows.is_some() as u32;
    for (i,f) in [SolidsFault::EmptyBatches,SolidsFault::StandInKept,SolidsFault::StoodUndrawn,SolidsFault::PlaceholderUnderStandIn,SolidsFault::DeclinedCasts].into_iter().enumerate(){
        h[8]|=u32::from(a.seeded(f))<<i;
    }
    for (i,&slot) in a.at.iter().flatten().enumerate(){h[20+i]=slot as u32}
    let mut parts=Vec::new();
    let mut stands=Vec::new();
    let mut dst=Vec::new();
    for (i,m) in s.models.iter().enumerate(){
        h[0]=m.ready as u32; h[9]=i as u32; h[10]=m.first; h[11]=m.entry.size[1];
        for (j,&n) in m.drawn.iter().flatten().enumerate(){h[12+j]=n;}
        parts.clear();
        for (part,&kind) in m.kinds.iter().enumerate(){
            let mut row=[kind as u32,0,0,0];
            if let Some(p)=m.parts.get(part){row[1..].copy_from_slice(&[p.indices[0],p.indices[1],p.vertices[0]]);}
            parts.extend(row);
        }
        stands.clear();
        for &((class,shape),_) in &m.stands {
            let held=&solids.shapes[shape].1;
            stands.extend([class as u32,shape as u32,held.first_index,held.reversed,held.count,held.base_vertex as u32]);
        }
        dst.resize(6+stands.len()+12*parts.len(),0);
        let plan=g3_native::g3_model_draw(&h,&parts,&stands,&mut dst).unwrap();
        assert_eq!(plan.status,0);
        for row in dst[..plan.completed as usize].chunks_exact(6) {
            let first=u64::from(row[5])<<32;
            let slot=row[1] as usize;
            let (pipeline,geometry)=match row[0] {
                1=>(a.pipelines[slot],m.geometry.unwrap()),
                2=>(a.missing[slot],a.placeholder.unwrap()),
                SOCKET_BATCH
                4=>{
                    let count=solids.batches((role,&mut *pass),at,first,m.stands.iter().map(|e|e.0));
                    assert!(g3_native::g3_model_work_note(&mut delta,0,count).unwrap());
                    continue;
                }
                _=>unreachable!()
            };
            PICK
            pass.draw(Batch::new(pipeline,geometry).range(row[2],row[3])
                .base_vertex(row[4] as i32).keys(first..first+(1<<32)));
            assert!(g3_native::g3_model_work_note(&mut delta,0,1).unwrap());
        }
    }
    let mut work=s.work.get();
    assert!(g3_native::g3_model_work_publish(&mut work,delta,cfg!(debug_assertions)).unwrap());
    s.work.set(work);
}
