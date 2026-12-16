    let context_names=contexts.iter().map(|c|c.0.as_str()).collect::<Vec<_>>();
    let side_names=tuples.iter().flat_map(|(_,s)|s.iter().map(String::as_str)).collect::<Vec<_>>();
    let rows_by_side=crate::export_dials::directory(&side_names,&context_names,false);
    let mut keys=vec![0;4];
    for name in &context_names{
        keys.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        keys.extend(name.as_bytes());
    }
    let (context_ids,_)=refs::index(&keys);
    let context_id=|name:&str|refs::ordinal(&keys,&context_ids,name);
    let modes_of=|context:&str|->Option<Modes>{
        let side=rows_by_side[context_id(context)?].checked_sub(1)?;
        Some(tuples[side/2].0.clone())
    };
