    let split=u32::try_from(plan.slots.len()).unwrap();
    let mut holds=vec![0;plan.slots.len()+plan.derives.len()];
    let mut rows=Vec::new();
    let mut pack=|id:usize,r:&Reads|{
        rows.extend([u32::try_from(id).unwrap(),named(r).is_some().into(),r.slots.len().try_into().unwrap(),r.derives.len().try_into().unwrap()]);
        rows.extend(r.slots.iter().chain(&r.derives).map(|&i|u32::try_from(i).unwrap()));
    };
    for (i,r) in inits.iter().enumerate(){pack(i,r)}
    for (i,r) in bodies.iter().flat_map(|r|&r.stores){
        if *i<plan.slots.len(){pack(*i,r)}
    }
    for (i,r) in derive_reads.iter().enumerate(){pack(plan.slots.len()+i,r)}
    assert!(cli_k::cli_sites(&rows,split,&mut holds).unwrap());
