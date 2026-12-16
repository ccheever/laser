        let stack_views=stack_views(&selected_plan);
        let mut need=-1;
        let needs_entry=loop {
            match regions_k::web_regions_preflight(!stack_views.is_empty(),dynamic_url,!plan.query_params.is_empty(),
                    literal_build,document.own_selection,need).unwrap() {
                8=>need=needs_router(&selected_plan,timers,&stack_views) as i32,
                9=>break Some(need==1),
                0=>break None,
                5=>return Err(format!("{file} was projected for its route alone, but keeps its activation")),
                6=>return Err("The document needs the full route entry".into()),
                _=>unreachable!(),
            }
        };
        let Some(needs_entry)=needs_entry else {continue;};
        let index=regions_k::web_regions_route_lookup(&route_names,&route_offsets,&route_table,
            name.as_bytes()).unwrap().checked_sub(1).expect("settled route name") as usize;
        let routes=links.get(file).into_iter().flatten().map(|h|targets[regions_k::web_regions_route_lookup(&href_bytes,&href_offsets,&href_table,h.as_bytes()).unwrap() as usize]).collect::<Vec<_>>();
        let press=regions_k::web_regions_press_targets(index as u32,&routes).unwrap();
