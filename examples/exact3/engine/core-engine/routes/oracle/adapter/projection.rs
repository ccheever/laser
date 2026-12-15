    let route = if ROUTES { session.route() } else { None };
    if k::ce_routes_projection(ROUTES,route.is_some(),false).unwrap()==0 {
        return Some(("/".into(),Entries::default()))
    }
    let (routes,value)=route?;
    let router=routes.router(value).expect("validated router");
    let url=routes.spelled(value,|router|spelled(plan,router)).flatten();
    if k::ce_routes_projection(ROUTES,true,url.is_some()).unwrap()==1 {return None}
    let mut entries=Entries::default();
    #[cfg(exact_native)]
    let selected=routes.table.routes.iter().position(|r|r.tab && r.name==router.tab);
    #[cfg(not(exact_native))]
    let selected=None::<usize>;
    let projected=wire::project_stacks_for_viewport(&routes.table,&router,routes.presentations(),routes.splits(),geom);
    let mut groups=Vec::new();
    for (i,(item,visit)) in projected.iter().zip(router.tabs.iter().flat_map(|t|t.stack.iter())).enumerate() {
        let mut d=[0;5];
        assert!(k::ce_routes_entry(cfg!(exact_native),selected.is_some(),i as _,item.presentation as _,
            item.modal_group.is_some(),item.modal_group.unwrap_or_default(),item.order,item.presented_stack,
            &groups,&mut d).unwrap());
        groups.push(d[2]);
        #[allow(unused_mut)]
        let mut row=Entry::new(item.visit_id,0,0,d[0],d[1],item.route,d[2],item.column as u32);
        #[cfg(exact_native)]
        {
            row.presented_stack=d[3];
            if d[4]!=0 {entries.pushed.insert(item.visit_id);}
        }
        entries.rows.insert(item.visit_id,(row,visit.url.clone()));
    }
    if !plan.route_splits.is_empty(){
        let (x,w,rtl,placeholder)=outlet_geometry(session,geom.width_px);
        if placeholder {
            let layout=wire::active_split_layout(&router,&projected,routes.splits(),geom,x,w,rtl,true);
            if let Some((route,col))=layout.placeholder {
                let visit=k::ce_routes_placeholder(route).unwrap();
                #[allow(unused_mut)]
                let mut row=Entry::new(visit,0,0,0,Presentation::Push as _,route,0,col as u32);
                #[cfg(exact_native)]
                if let Some(tab)=selected {row.presented_stack=tab as u32+1;}
                entries.rows.insert(visit,(row,String::new()));
            }
        }
    }
    if let Some((_,visit))=inspected_pair(&router,&entries,plan) {
        entries.rows.get_mut(&visit).unwrap().0.presentation=Presentation::Inspector as u32;
    }
    Some((url?,entries))
