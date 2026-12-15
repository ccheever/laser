from .install import replace,section,part,dependency

def patch(s):
    s='use routes_k as k;\n'+dependency()+s
    s=replace(s,'attach','''
        let row=&mut self.rows.get_mut(&inspector.visit).unwrap().0;
        let pair=k::ce_routes_place_inspector(inspector.visit,true).unwrap();
        row.column=(pair>>32) as _;
        row.modal_group=pair as _;
        self.inspector=Some(inspector);''')
    s=replace(s,'detach','''
        let row=&mut self.rows.get_mut(&visit).unwrap().0;
        let pair=k::ce_routes_place_inspector(visit,false).unwrap();
        row.column=(pair>>32) as _;
        row.modal_group=pair as _;
        self.inspector=None;''')
    s=section(s,'    (base.modal_group','\n}', '''
    let inspectors:Vec<_>=plan.route_inspectors.iter().map(|r|r.route.0).collect();
    k::ce_routes_pair(base.modal_group,base.column,panel.route,&inspectors).unwrap().then_some((detail.id,info.id))''')
    s=section(s,'        let has_tabs','    let top = exact_route::top(router)?;', '''
        let mut pool=std::collections::BTreeMap::new();
        let mut intern=|name:&str|{let next=pool.len() as u32;*pool.entry(name.to_owned()).or_insert(next)};
        let names:Vec<_>=plan.routes.iter().map(|r|intern(plan.str(r.name))).collect();
        let tabs:Vec<_>=plan.routes.iter().map(|r|r.tab as u32).collect();
        let active:Vec<_>=router.tabs.iter().map(|t|intern(&t.name)).collect();
        if !k::ce_routes_declared(&names,&tabs,&active).unwrap(){return None}
    }''')
    s=section(s,'    let width_px','pub(super) fn width_class', '''
    let mut split=vec![fold.hinge_x.to_bits(),fold.hinge_w.to_bits()];
    if let (Some(a),Some(b))=(fold.segment(0,0),fold.segment(1,0)){
        split.extend([a.x.to_bits(),a.width.to_bits(),b.x.to_bits(),b.width.to_bits()]);
    }
    let mut d=[0;4];
    assert_eq!(k::ce_routes_geometry(viewport.width,fold.cols as _,fold.separating,&split,&mut d).unwrap(),0);
    exact_route::ViewportGeometry{width_px:d[0],dual_screen:d[1]!=0,hinge:(d[2]!=0).then_some(exact_route::HingeRect{x_px:d[2],width_px:d[3]})}
}
''')
    s=replace(s,'width_class','''
    if k::ce_routes_regular(viewport.width,exact_route::ViewportGeometry::COMPACT_MAX_PX).unwrap(){
        exact_route::WidthClass::Regular
    }else{exact_route::WidthClass::Compact}''')
    s=replace(s,'outlet_geometry','''
    let reader=session.reader();
    let mut g=[0,fallback_width,0,0,0];
    for i in 0..reader.len(){
        let Some(row)=reader.node_at(i) else{continue};
        let back=row.properties.string(exact_core::scene_delta::StringProperty::NavigationBack).is_some();
        let (x,w,rtl)=row.layout.map(|l|(l.rect.x,l.rect.width,l.direction==exact_core::style_ir::Direction::Rtl)).unwrap_or_default();
        assert!(k::ce_routes_outlet(back,row.layout.is_some(),x,w,rtl,publication::is_split_placeholder(&row),&mut g).unwrap());
    }
    (g[0],g[1],g[2]!=0,g[3]!=0)''')
    s=replace(s,'split_thresholds_crossed','''
    let thresholds:Vec<_>=plan.route_splits.iter().map(|s|s.min_width).collect();
    k::ce_routes_crossed(old.width,next.width,&thresholds).unwrap()''')
    s=section(s,'fn scene_presentation','/// A committed router','')
    s=replace(s,'projection',part('projection'))
    s=replace(s,'seat','''
    let Some((routes,value))=session.route() else{return 0..0};
    let router=routes.router(value).expect("validated router");
    let declared=routes.table.routes.iter().any(|r|r.tab && r.name==router.tab);
    let (counts,matching):(Vec<_>,Vec<_>)=router.tabs.iter().map(|t|(t.stack.len() as u32,(t.name==router.tab) as u32)).unzip();
    let pair=k::ce_selected_tab_orders(declared,&counts,&matching).unwrap();
    (pair>>32) as u32..pair as u32''')
    s=s.replace('pair == Some((held.detail, held.visit)) && session.reader().get(held.slot).is_some()', 'k::ce_routes_keep_inspector(held.detail,held.visit,pair.unwrap_or_default().0,pair.unwrap_or_default().1,pair.is_some(),session.reader().get(held.slot).is_some()).unwrap()')
    s=s.replace('spelling.is_some_and(|spelling| spelling.is_some())','k::ce_session_routes(match spelling{None=>0,Some(None)=>1,Some(Some(_))=>2}).unwrap()')
    s=s.replace('exact_route::replace_entity(table, router, &resolve(location), &id_qs).0','''match k::ce_replace(id_qs.len() as _).unwrap(){
                    1=>wire::replace(table,router,&resolve(location)).0,
                    _=>wire::replace_entity(table,router,&resolve(location),&id_qs).0
                }''')
    s=s.replace('if verdict == Verdict::Accepted && !self.plan.route_guards.is_empty() {','''#[cfg(not(exact_core_no_std))]
        if k::ce_reset(false,verdict==Verdict::Accepted,!self.plan.route_guards.is_empty(),self.window.app.is_some()).unwrap(){''')
    s=section(s,'        if self\n            .session','            self.view.entries.detach', '''
        if k::ce_routes_expire(true,self.session.is_some(),self.session.as_ref().is_some_and(|s| s.reader().get(held.slot).is_some())).unwrap(){''')
    s=section(s,'        if top != visit','        self.view.covered.clear();', '''
        let shown=self.view.scene.snapshot().rows::<Entry>().get(&visit).map(|p|p.0.node);
        let report=Inspector{visit,detail,slot};
        let entries=&mut self.view.entries;
        if !k::ce_attach_inspector(visit,top,owner.node,shown.unwrap_or_default(),shown.is_some(),attached,entries.inspector==Some(report)).unwrap(){return Verdict::Idle}
        if attached {entries.attach(report)}else{entries.detach(visit)}''')
    s=s.replace('.filter(|i| i.visit == top)', '.filter(|i|k::ce_routes_detail(true,i.visit,top).unwrap())')
    s=section(s,'                if let Some(i) =','            },\n            writes,', '''
                let top=exact_route::top(&router).map(|e|e.id);
                match k::ce_routes_back(inspector.is_some(),top.is_some(),inspector.map_or(0,|i|i.visit),top.unwrap_or_default(),tab.is_some()).unwrap(){
                    2=>wire::dismiss_group(table,router,k::ce_dismiss_modal(true,inspector.unwrap().detail,0).unwrap()).0,
                    1=>wire::select(table,router,&tab.unwrap()).0,
                    _=>wire::back(table,router).0
                }''')
    s=s.replace('exact_route::dismiss_group(table, router, modal_root_visit)','wire::dismiss_group(table,router,k::ce_dismiss_modal(false,0,modal_root_visit).unwrap())')
    s=section(s,'            .map(|r| match r.presentation','            .collect();','''            .map(|r| {
                use exact_route::StackPresentation::*;
                [Push,Sheet,FullScreen,ModalOnCompact][k::ce_dismiss(r.presentation as u32).unwrap() as usize]
            })''')
    for verb in ['go','reset','dismiss']:
        s=s.replace('exact_route::'+verb+'(', 'wire::'+verb+'(')
    s=s.replace('self.navigate(', 'self.navigate(false,').replace('fn navigate(\n        &mut self,','fn navigate(\n        &mut self,force:bool,')
    s=replace(s,'navigate',part('turn'))
    s=replace(s,'apply_restored_router','''
        let mut writes=Vec::new();
        let verdict=self.navigate(force_hold,|_,_,_,_|router,&mut writes);
        self.record(Cause::Open(self.url.clone()),verdict,writes);
        verdict''')
    s=replace(s,'set_back_to_first_tab','''
        let mut d=[0];
        assert!(k::ce_set_back_to_first_tab(enabled,&mut d).unwrap());
        self.window.back_to_first_tab=d[0]!=0;''')
    s=s.replace('!ROUTES || !self.window.back_to_first_tab || self.window.rooted','!k::ce_routes_tab_return(ROUTES,self.window.back_to_first_tab,self.window.rooted).unwrap()')
    s=replace(s,'back_top_visit','''
        let (r,v)=ROUTES.then(||self.session.as_ref()?.route())??;
        let pop=r.back_top_visit(v);
        let tab=pop.is_none().then(||self.tab_return()).flatten();
        match k::ce_back_top_visit(ROUTES,true,pop.is_some(),tab.is_some()).unwrap(){
            1=>pop,2=>tab.map(|p|p.0),_=>None
        }''')
    s=s.replace('r.back_popped_visits(v, dismiss_root)','''match k::ce_back_popped_visits(ROUTES,true,r.back_top_visit(v).is_some(),dismiss_root.is_some()).unwrap(){
            1=>r.back_popped_visits(v,None),2=>r.back_popped_visits(v,dismiss_root),_=>Vec::new()
        }''')
    s=section(s,'#[cfg(feature = "development")]\nstd::thread_local!',"/// The router link",part('diagnostic'))
    return fences(s)

def fences(s):
    s=replace(s,'post_back_fenced','''
        self.back_fences.2=Verdict::ALL[k::ce_last_dispatch_verdict(self.back_fences.2 as _,true).unwrap() as usize];
        if k::ce_post_back_fenced(ROUTES,true,false,false,false,false,false,false,0,0).unwrap()!=3{return Verdict::Dropped}
        let verdict=self.post(Event::Back);
        if verdict==Verdict::Queued {self.push_queue_fence(expected_visit);}
        verdict''')
    s=replace(s,'post_back_fenced','''
        if k::ce_post_back_fenced(ROUTES,false,false,false,false,false,false,false,0,0).unwrap()!=1{return Verdict::Dropped}
        self.sync_auth_fence();
        #[cfg(exact_native)]
        let show=self.has_pending_dialog_show();
        #[cfg(not(exact_native))]
        let show=false;
        let top=expected_visit.and_then(|_|self.back_top_visit());
        if k::ce_post_back_fenced(ROUTES,false,true,show,!self.queue.is_empty(),self.deadline().is_some(),
            expected_visit.is_some(),top.is_some(),expected_visit.unwrap_or_default(),top.unwrap_or_default()).unwrap()==2 {
            self.post(Event::Back)
        }else{Verdict::Dropped}''',1)
    s=replace(s,'last_dispatch_verdict','Verdict::ALL[k::ce_last_dispatch_verdict(self.back_fences.2 as _,false).unwrap() as usize]')
    s=replace(s,'push_queue_fence','''
        let mut d=[0];
        if k::ce_fence_last_queued_for_dialog(self.back_fences.0,self.queue.len() as _,&mut d).unwrap(){
            self.back_fences.1.push((d[0],expected_visit));
        }''')
    s=replace(s,'advance_back_fence_on_pop','''
        self.back_fences.2=Verdict::ALL[k::ce_last_dispatch_verdict(self.back_fences.2 as _,true).unwrap() as usize];
        let seq:Vec<_>=self.back_fences.1.iter().map(|p|p.0).collect();
        let mut d=[0;2];
        let matched=k::ce_routes_pop(self.back_fences.0,&seq,&mut d).unwrap();
        self.back_fences.0=d[0];
        let removed=self.back_fences.1.drain(..d[1] as usize).next_back();
        matched.then(||removed.unwrap().1)''')
    return s
