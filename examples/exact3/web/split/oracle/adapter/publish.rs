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
    let mut region_files=Files::new();
    for (i,module) in modules.values().enumerate() {
        region_files.insert(path(i).to_owned(),module.as_bytes().to_vec());
    }
    region_files.insert(path(size-1).to_owned(),runtime.into_bytes());
    let runtime=path(size-1);
    let mut entries=Vec::new();
    for (file,index,range) in placed {
        let html=files.get_mut(&file).ok_or("Missing data split document")?;
        let route=plan.str(plan.routes[index].name);
        let slots=chain(plan,index).into_iter().map(|r|keys.binary_search(&r).map_or(u32::MAX,|i|i as u32)).collect::<Vec<_>>();
        let mut selected=vec![0;slots.len()];
        let n=split_k::web_split_open(&slots,&info,&mut selected).unwrap();
        let routes=selected[..usize::try_from(n).unwrap()].iter().map(|&i|(keys[i as usize],path(i as usize))).collect::<Vec<_>>();
        let (map,loader)=if n==0 {("",String::new())} else {(markup,boot(runtime,&routes))};
        let edited=super::split_write(html.len()+map.len()+loader.len()+64,|dst|split_k::web_split_document(
            html,u32::try_from(range.start).unwrap(),u32::try_from(range.end).unwrap(),map.as_bytes(),loader.as_bytes(),dst))?;
        *html=edited.into_bytes();
        if n==0 {continue}
        import_map.insert(file.clone(),(range.start..range.start+map.len(),digest.to_owned()));
        entries.push((file.clone(),route));
        outcome.scripted.push(file);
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
