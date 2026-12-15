        if k::ce_routes_turn(0,ROUTES,force).unwrap()!=1 {return Verdict::CommitRefused}
        let sample=self.sample_turn_clock();
        let session=self.session.as_mut().expect("open document");
        let route=session.route();
        if k::ce_routes_turn(1,route.is_some(),force).unwrap()!=2 {return Verdict::CommitRefused}
        let (routes,current)=route.unwrap();
        let router=routes.router(current).expect("settled router");
        let next=if let Some(replacement)=replacement {replacement} else {
            let top=exact_route::top(&router).map(|e|e.id);
            let op=k::ce_routes_command_kind(intent,routes.identity_queries().len() as _,front.is_some(),
                front.unwrap_or_default(),top.is_some(),top.unwrap_or_default(),raw.is_some()).unwrap();
            let resolved;
            let mut args=wire::Args{op:op&255,width:k::ce_routes_width(self.window.viewport.width).unwrap(),..Default::default()};
            if op&256!=0 { resolved=routes.resolve_redirect(raw.unwrap());args.arg=&resolved; }
            if op&512!=0 { args.queries=routes.identity_queries(); }
            if op&1024!=0 {args.arg=raw.unwrap();}
            if op&2048!=0 {args.root=root;}
            if op&4096!=0 {args.presentations=routes.presentations();}
            args.change(&routes.table,&router)
        };
        let value=routes.value(&next);
        if k::ce_routes_turn(2,&value!=current,force).unwrap()==3 {
            let ok=session.set_route(value,sample).is_ok();
            if k::ce_routes_turn(3,ok,force).unwrap()!=4 {return Verdict::CommitRefused}
            let slot=self.plan.router.unwrap();
            writes.push(journal::write(&self.plan,slot,session.slot(slot).unwrap()));
            #[cfg(test)]
            if self.tests.seed==Seed::StaleRoute {
                self.view.status.changed(true);
                return Verdict::Accepted;
            }
            reproject::<DATA,ROUTES,SELECT>(&self.plan,session,self.window.split_geometry(),
                &mut self.url,&mut self.view.entries,&self.view.covered);
            self.view.status.changed(true);
            self.sync_window_target();
        }
        Verdict::Accepted
