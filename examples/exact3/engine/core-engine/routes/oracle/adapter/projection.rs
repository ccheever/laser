    let route = if ROUTES { session.route() } else { None };
    if k::ce_routes_projection(ROUTES,route.is_some(),false).unwrap()==0 {
        return Some(("/".into(),Entries::default()))
    }
    let (routes,value)=route?;
    let router=routes.router(value).expect("validated router");
    let url=routes.spelled(value,|router|spelled(plan,router)).flatten();
    if k::ce_routes_projection(ROUTES,true,url.is_some()).unwrap()==1 {return None}
    let placeholder=!plan.route_splits.is_empty() && outlet_geometry(session,geom.width_px).3;
    let args=wire::Args{presentations:routes.presentations(),splits:routes.splits(),
        width:geom.width_px,dual:geom.dual_screen,placeholder,..Default::default()};
    let packet=args.project(&routes.table,&router);
    let urls:Vec<_>=router.tabs.iter().flat_map(|t|t.stack.iter().map(|v|&v.url)).collect();
    let inspectors:Vec<_>=plan.route_inspectors.iter().map(|r|r.route.0).collect();
    let mut entries=Entries{visits:vec![Default::default();urls.len()+1],..Default::default()};
    assert!(k::ce_routes_index(cfg!(exact_native),&packet,&inspectors,&mut vec![0;urls.len()],
        &mut entries.visits,&mut entries.state).unwrap());
    entries.visits.truncate(entries.state[0] as usize);
    for v in &entries.visits {
        let url=v.origin.checked_sub(1).map(|p|urls[p as usize].clone()).unwrap_or_default();
        #[allow(unused_mut)]
        let mut row=Entry::new(v.id,0,0,v.order,v.presentation,v.route,v.group,v.column);
        #[cfg(exact_native)]
        {
            row.presented_stack=v.stack;
            if v.pushed!=0 {entries.pushed.insert(v.id);}
        }
        entries.rows.insert(v.id,(row,url));
    }
    Some((url?,entries))
