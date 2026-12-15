    let wrapped = Plan::new(plan);
    let (store,spans)=name_rows(names.iter(),plan.resources.iter().map(|r|plan.str(r.source)));
    let mut selected=vec![0;plan.resources.len()];
    let n=k::web_data_admit_resources(&store,&spans,names.len() as u32,&mut selected).unwrap();
    if n!=selected.len() as i64 {return Err("invalid app source table".into())}
    for (row,present) in plan.resources.iter().zip(selected) {
        if present==0 {continue}
