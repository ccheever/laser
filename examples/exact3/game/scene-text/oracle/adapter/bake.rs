    let mut own=vec![];
    let mut edges=vec![];
    let mut ends=vec![];
    for p in &verdict.parts{
        own.push(u8::from(!p.entities.is_empty()));
        for u in &p.uses{edges.push(b.by_name[u.part.as_str()] as u32)}
        ends.push(edges.len() as u32);
    }
    let mut memo=vec![0;own.len()];
    assert!(st_k::st_emitting(&own,&ends,&edges,&mut memo).unwrap());
    b.emits=memo.into_iter().map(|e|e!=0).collect();
