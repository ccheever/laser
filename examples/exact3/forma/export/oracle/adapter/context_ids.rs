    let context_names=contexts.iter().map(|c|c.0.as_str()).collect::<Vec<_>>();
    let side_names=tuples.iter().flat_map(|(_,s)|s.iter().map(String::as_str)).collect::<Vec<_>>();
    let rows_by_side=crate::export_dials::directory(&side_names,&context_names,false);
    let context_ids=crate::export_dials::directory(&context_names,&context_names,false);
    let positions=context_names.iter().copied().zip(context_ids).collect::<HashMap<_,_>>();
    let context_id=|name:&str|positions.get(name).and_then(|i|i.checked_sub(1));
    let modes_of=|context:&str|->Option<Modes>{
        let side=rows_by_side[context_id(context)?].checked_sub(1)?;
        Some(tuples[side/2].0.clone())
    };
