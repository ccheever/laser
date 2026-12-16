from .install import replace,section,part,dependency

def patch(s):
    s=section(s,'#[derive(Default)]','/// The location table',part('entries'))
    s='use routes_k as k;\n'+part('names')+part('top')+part('display')+dependency()+s
    s=section(s,'        let has_tabs','    let top = exact_route::top(router)?;', '''
        let mut pool=Names::default();
        let mut intern=|name:&str|pool.name(name);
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
    let mut pool=Names::default();
    let active=pool.name(&router.tab);
    let (rows,tabs):(Vec<_>,Vec<_>)=routes.table.routes.iter().map(|r|(pool.name(&r.name),r.tab as u32)).unzip();
    let (names,counts):(Vec<_>,Vec<_>)=router.tabs.iter().map(|t|(pool.name(&t.name),t.stack.len() as u32)).unzip();
    let pair=k::ce_routes_orders(active,&rows,&tabs,&names,&counts,&mut vec![0;names.len()]).unwrap();
    (pair>>32) as u32..pair as u32''')
    s=section(s,'        if let Some(held) = entries.inspector','        (*url, *entries)', '''
        if let Some(held)=entries.inspector(){
            let live=session.reader().get(held.slot).map(|_|0);
            next.place(1,held,0,live,true);
        }''')
    s=s.replace('spelling.is_some_and(|spelling| spelling.is_some())','k::ce_session_routes(match spelling{None=>0,Some(None)=>1,Some(Some(_))=>2}).unwrap()')
    s=s.replace('self.view.entries.inspector','self.view.entries.inspector()')
    s=section(s,'        if self\n            .session','            self.view.covered.clear();', '''
        if k::ce_routes_expire(true,self.session.is_some(),self.session.as_ref().is_some_and(|s|s.reader().get(held.slot).is_some())).unwrap(){
            self.view.entries.place(2,held,0,None,false);''')
    s=section(s,'        let Some((detail, top))','        self.view.covered.clear();', '''
        let shown=self.view.scene.snapshot().rows::<Entry>().get(&visit).map(|p|p.0.node);
        let entries=&mut self.view.entries;
        let report=Inspector{visit,detail:entries.state[2],slot};
        if !entries.place(0,report,owner.node,shown,attached){return Verdict::Idle}''')
    s=s.replace('.filter(|i| i.visit == top)', '.filter(|i|k::ce_routes_detail(true,i.visit,top).unwrap())')
    s=replace(s,'go','self.navigate(1,Some(location),0,None,None,false,writes)')
    for method,op in [('replace',2),('reset',3),('apply_local_fence_reset',3)]:
        reset=''
        if method=='reset':
            reset='''
            #[cfg(not(exact_core_no_std))]
            if k::ce_reset(false,verdict==Verdict::Accepted,!self.plan.route_guards.is_empty(),self.window.app.is_some()).unwrap(){
                self.broadcast_auth_fence_if_attached();
            }
            '''
        s=replace(s,method,f'''
            let mut writes=Vec::new();
            let verdict=self.navigate({op},Some(location),0,None,None,false,&mut writes);
            {reset}
            self.record(Cause::Open(self.url.clone()),verdict,writes);
            verdict''')
    s=section(s,'        let inspector = self.live_inspector();','    }\n\n    /// Atomically dismiss a modal', '''
        let inspector=self.live_inspector();
        let tab=self.tab_return().map(|(_,name)|String::from(name));
        self.navigate(5,tab.as_deref(),inspector.map_or(0,|p|p.detail),inspector.map(|p|p.visit),None,false,writes)''')
    s=replace(s,'dismiss_modal_writes','self.navigate(6,None,modal_root_visit,None,None,false,writes)')
    s=replace(s,'dismiss','''
        let mut writes=Vec::new();
        let verdict=self.navigate(7,None,0,None,None,false,&mut writes);
        self.record(Cause::Open(self.url.clone()),verdict,writes);
        verdict''')
    s=replace(s,'set_router_value','self.navigate(0,None,0,None,Some(router),false,writes)')
    s=section(s,'        step: impl FnOnce(', '        writes: &mut Vec<Write>,','''
        intent:u32,raw:Option<&str>,root:u64,front:Option<u64>,
        replacement:Option<exact_route::Router>,force:bool,''')
    s=replace(s,'navigate',part('turn'))
    s=replace(s,'apply_restored_router','''
        let mut writes=Vec::new();
        let verdict=self.navigate(0,None,0,None,Some(router),force_hold,&mut writes);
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
    return fences(s).replace('exact_route::top(', 'route_top(').replace('top.location()', 'route_location(top)')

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

    s=s.replace('    fn push_queue_fence(','''    fn fence_step(&mut self,push:bool,want:Option<u64>)->Option<Option<u64>>{
        let mut words:Vec<_>=self.back_fences.1.iter().flat_map(|(seq,v)|[*seq,v.is_some() as u64,v.unwrap_or_default()]).collect();
        if push {words.extend([0;3])}
        let mut result=[0;5];
        let mut scratch=vec![0;words.len()/3];
        assert!(k::ce_routes_fences(push,self.back_fences.0,self.queue.len() as _,want.is_some(),
            want.unwrap_or_default(),&mut words,&mut scratch,&mut result).unwrap());
        self.back_fences.0=result[0];
        self.back_fences.1.clear();
        self.back_fences.1.extend(words.chunks_exact(3).take(result[1] as usize).map(|p|(p[0],(p[1]!=0).then_some(p[2]))));
        (result[2]!=0).then_some((result[3]!=0).then_some(result[4]))
    }

    #[cfg(exact_back_fence_active)]
    fn push_queue_fence(''')
    s=replace(s,'push_queue_fence','self.fence_step(true,expected_visit);')
    s=replace(s,'advance_back_fence_on_pop','''
        self.back_fences.2=Verdict::ALL[k::ce_last_dispatch_verdict(self.back_fences.2 as _,true).unwrap() as usize];
        self.fence_step(false,None)''')
    return s
