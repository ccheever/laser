    let (store,rows)=super::split_pairs(modules.iter().map(|(name,source)|(*name,source.as_str())));
    let size=modules.len()+1;
    let mut paths=vec![0;54*size];
    let mut digest=[0;44];
    let mut order=vec![0;size];
    let mut info=vec![0;size];
    let mut pairs=vec![0;size*4];
    let mut markup=vec![0;256+size*128];
    #[cfg(test)]
    let omit=census.publication_work.omit_data_integrity as u8;
    #[cfg(not(test))]
    let omit=0;
    let lib=library.as_deref().unwrap_or_default();
    let runtime=super::split_write(lib.len()+2048+128*size,|dst| split_k::web_regions_data_split(
        &store,&rows,lib.as_bytes(),library.is_some() as u8,omit,&mut paths,&mut info,&mut order,&mut pairs,
        dst,&mut markup,&mut digest))?;
    let path=|i:usize| std::str::from_utf8(&paths[i*54..i*54+54]).unwrap();
    let markup=std::str::from_utf8(&markup[..info[0] as usize]).unwrap();
    let digest=std::str::from_utf8(&digest).unwrap();
    let keys=modules.keys().copied().collect::<Vec<_>>();
    let (mut pool,assets)=super::split_pairs(modules.values().enumerate()
        .map(|(i,m)|(path(i),m.as_str())).chain([(path(size-1),runtime.as_str())]));
    let mut edits=Vec::new();
    let mut span=|s:&str| {
        let start=u32::try_from(pool.len()).unwrap();
        pool.extend_from_slice(s.as_bytes());
        [start,u32::try_from(s.len()).unwrap()]
    };
    let runtime=path(size-1);
    let mut entries=Vec::new();
    for (file,index,range) in placed {
        let route=plan.str(plan.routes[index].name);
        let slots=chain(plan,index)?.into_iter().map(|r|keys.binary_search(&r).map_or(u32::MAX,|i|i as u32)).collect::<Vec<_>>();
        let mut selected=vec![0;slots.len()];
        let n=split_k::web_split_open(&slots,&info,&mut selected).unwrap();
        let routes=selected[..usize::try_from(n).unwrap()].iter().map(|&i|(keys[i as usize],path(i as usize))).collect::<Vec<_>>();
        let (map,loader)=if n==0 {("",String::new())} else {(markup,boot(runtime,&routes))};
        edits.extend(span(&file));
        edits.extend([u32::try_from(range.start).unwrap(),u32::try_from(range.end).unwrap()]);
        edits.extend(span(map));
        edits.extend(span(&loader));
        if n==0 {continue}
        import_map.insert(file.clone(),(range.start..range.start+map.len(),digest.to_owned()));
        entries.push((file.clone(),route));
        outcome.scripted.push(file);
    }
    let mut dst=vec![0;flat.len().saturating_add(pool.len()).saturating_add(64).min(u32::MAX as usize)];
    loop {
        match split_k::web_split_files(&flat,&pool,&edits,&assets,&mut dst).unwrap() {
            -1=>dst.resize(super::split_growth(dst.len())?,0),
            -4=>return Err("Missing data split document".into()),
            n if n<0=>return Err(format!("split map error {n}")),
            n=>{*files=super::split_map::unflat(&dst[..n as usize]);break}
        }
    }
    let patterns=plan.routes.iter().map(|row|(plan.str(row.name),plan.str(row.pattern)));
    let (store,rows)=super::split_pairs(keys.iter().enumerate().map(|(i,name)|(*name,path(i)))
        .chain(patterns).chain(entries.iter().map(|(file,route)|(file.as_str(),*route))));
    let mut slots=vec![0;rows.len()/4];
    let value=super::split_write(store.len()+512,|dst|split_k::web_split_census(
        &store,runtime.as_bytes(),&rows,u32::try_from(keys.len()).unwrap(),
        u32::try_from(plan.routes.len()).unwrap(),&mut slots,dst))?;
    if value.is_empty() {return Ok(outcome)}
    census.regions=Some(serde_json::from_str(&value).map_err(|e|e.to_string())?);
