    let visits=router.tabs.iter().flat_map(|t|t.stack.iter());
    let (counts,selected_tab):(Vec<_>,Vec<_>)=router.tabs.iter()
        .map(|t|(t.stack.len() as u32,(t.name==router.tab) as u32)).unzip();
    let range=ce_bindings::ce_selected_tab_orders(true,&counts,&selected_tab).unwrap();
    #[cfg(exact_native)]
    let tab=selected.map_or(0,|i|i as u64+1);
    #[cfg(not(exact_native))]
    let tab=0;
    let mut packet=vec![tab,range>>32,range as u32 as u64,0,0,projected.len() as u64];
    for (p,v) in projected.iter().zip(visits) {
        packet.extend([p.visit_id,p.route.into(),p.presented_stack.into(),p.order.into(),
            p.column.into(),p.modal_group.unwrap_or_default(),p.presentation as u64,p.modal_group.is_some() as u64]);
        entries.rows.urls.push(ce_bindings::CeSpan{
            first:entries.rows.text.len().try_into().unwrap(),
            count:v.url.len().try_into().unwrap()});
        entries.rows.text.push_str(&v.url);
    }
    if !plan.route_splits.is_empty() {
        let (x,w,rtl,ph)=outlet_geometry(session,geom.width_px);
        if ph {
            let active=exact_route::active_split_layout(&router,&projected,routes.splits(),geom,x,w,rtl,true);
            if let Some((id,col))=active.placeholder {packet[3]=id.into();packet[4]=col.into();}
        }
    }
    let inspectors=plan.route_inspectors.iter().map(|r|r.route.0).collect::<Vec<_>>();
    entries.rows.visits.resize(projected.len()+1,Default::default());
    assert!(ce_bindings::ce_routes_index(cfg!(exact_native),&packet,&inspectors,
        &mut vec![0;projected.len()],&mut entries.rows.visits,&mut entries.state).unwrap());
    entries.rows.visits.truncate(entries.state[0] as usize);
    let rows=&mut entries.rows;
    rows.spans.resize(rows.visits.len(),Default::default());
    assert!(ce_bindings::ce_routes_publication(&rows.visits,&entries.state,&rows.urls,
        rows.text.len().try_into().unwrap(),&mut rows.spans).unwrap());
