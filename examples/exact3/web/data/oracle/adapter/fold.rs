    let flags:Vec<_>=selected.iter().map(|v|u32::from(*v)).collect();
    let ids:Vec<_>=answers.iter().map(|v|v.map_or(u32::MAX,|v|v.0)).collect();
    let steps:Vec<_>=reads.iter().flat_map(|s|[s.pc as u32,s.op as u32,s.args[0] as u32]).collect();
    let mut map=vec![0;flags.len()];
    match k::web_rust_bake_entry_fold(&flags,&ids,&steps,settled.0,idle.0,failure.map_or(u32::MAX,|v|v.0),&mut map,folded.code.to_mut()).unwrap() {
        0=>{},
        3=>return Err("the plan has no Failure shape".into()),
        4=>return Err("the call can refresh at run time".into()),
        _=>return Err("invalid resource reads".into())
    }
    let positions:Vec<_>=map.into_iter().map(|x|(x!=u32::MAX).then_some(exact_plan::ResourcesId(x))).collect();
