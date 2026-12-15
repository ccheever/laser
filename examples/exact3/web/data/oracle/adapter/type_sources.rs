fn selected_names(plan:&exact_plan::Plan)->Vec<String>{
    let mut store=Vec::new();
    let mut rows=Vec::new();
    for row in &plan.sources {
        let name=plan.str(row.name);
        let flags=u32::from(plan.fetch_named(name).is_some()) | (u32::from(plan.module_named(name).is_some())<<1);
        rows.extend([store.len() as u32,name.len() as u32,flags]);
        store.extend_from_slice(name.as_bytes());
    }
    let mut selected=vec![0;plan.sources.len()];
    let n=k::web_data_type_sources(&store,&rows,&mut selected).unwrap();
    selected[..usize::try_from(n).unwrap()].iter().map(|&id|plan.str(plan.sources[id as usize].name).to_owned()).collect()
}
