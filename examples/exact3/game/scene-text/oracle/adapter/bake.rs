    let mut own=vec![];
    let mut edges=vec![];
    let mut ends=vec![];
    for p in &verdict.parts{
        own.push(u8::from(!p.entities.is_empty()));
        for u in &p.uses{edges.push(u32::try_from(b.by_name[u.part.as_str()]).map_err(|_| "part index exceeds ABI")?)}
        ends.push(u32::try_from(edges.len()).map_err(|_| "include count exceeds ABI")?);
    }
    let mut memo=vec![0;own.len()];
    assert!(st_k::st_emitting(&own,&ends,&edges,&mut memo).unwrap());
    b.emits=memo.into_iter().map(|e|e!=0).collect();
