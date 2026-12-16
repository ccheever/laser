    let urls:Vec<_>=router.tabs.iter().flat_map(|tab|tab.stack.iter().map(|v|v.url.as_str())).collect();
    let mut packet=vec![0u64;6];
    #[cfg(exact_native)]
    {packet[0]=selected.map_or(0,|i|i as u64+1);}
    let mut cursor=0;
    for tab in &router.tabs {
        let end=cursor+tab.stack.len() as u64;
        if tab.name==router.tab {packet[1]=cursor;packet[2]=end;}
        cursor=end;
    }
    if !plan.route_splits.is_empty() {
        let (x,w,rtl,placeholder)=outlet_geometry(session,geom.width_px);
        if placeholder {
            let active=exact_route::active_split_layout(&router,&projected,routes.splits(),geom,x,w,rtl,true);
            if let Some((route,col))=active.placeholder {packet[3]=route as _;packet[4]=col as _;}
        }
    }
    packet[5]=projected.len() as _;
    for p in &projected {
        packet.extend([p.visit_id,p.route as _,p.presented_stack as _,p.order as _,p.column as _,
            p.modal_group.unwrap_or(0),scene_presentation(p.presentation) as u64,p.modal_group.is_some() as _]);
    }
    let inspectors:Vec<_>=plan.route_inspectors.iter().map(|r|r.route.0).collect();
    let lengths:Vec<_>=urls.iter().map(|s|u32::try_from(s.len()).unwrap()).collect();
    let bytes=urls.concat();
    let mut rows=vec![Default::default();urls.len()+1];
    let mut ctrl=[0;7];
    let mut spans=vec![0;3*rows.len()];
    assert!(publish_k::ce_publish_visits(cfg!(exact_native),&packet,&inspectors,&lengths,
        &mut vec![0;urls.len()],&mut rows,&mut ctrl,&mut spans).unwrap());
    for (v,span) in rows[..ctrl[0] as usize].iter().zip(spans.chunks_exact(3)){
        #[allow(unused_mut)]
        let mut row=Entry::new(v.id,0,0,v.order,v.presentation,v.route,v.group,v.column);
        #[cfg(exact_native)]
        {
            row.presented_stack=v.stack;
            if span[0]==3 {entries.pushed.insert(v.id);}
        }
        let start=span[1] as usize;
        entries.rows.insert(v.id,(row,bytes[start..start+span[2] as usize].to_owned()));
    }
