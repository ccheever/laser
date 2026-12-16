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
    let mut entries=Entries::default();
    let rows=&mut entries.rows;
    for v in router.tabs.iter().flat_map(|t| &t.stack) {
        rows.urls.push(k::CeSpan{first:rows.text.len().try_into().unwrap(),count:v.url.len().try_into().unwrap()});
        rows.text.push_str(&v.url);
    }
    let inspectors:Vec<_>=plan.route_inspectors.iter().map(|r|r.route.0).collect();
    rows.visits.resize(rows.urls.len()+1,Default::default());
    assert!(k::ce_routes_index(cfg!(exact_native),&packet,&inspectors,&mut vec![0;rows.urls.len()],
        &mut rows.visits,&mut entries.state).unwrap());
    rows.visits.truncate(entries.state[0] as usize);
    rows.spans.resize(rows.visits.len(),Default::default());
    assert!(k::ce_routes_publication(&rows.visits,&entries.state,&rows.urls,
        rows.text.len().try_into().unwrap(),&mut rows.spans).unwrap());
    Some((url?,entries))
