        if k::ce_routes_turn(0,ROUTES,force).unwrap()!=1 {return Verdict::CommitRefused}
        let sample=self.sample_turn_clock();
        let session=self.session.as_mut().expect("open document");
        let route=session.route();
        if k::ce_routes_turn(1,route.is_some(),force).unwrap()!=2 {return Verdict::CommitRefused}
        let (routes,current)=route.unwrap();
        let router=routes.router(current).expect("settled router");
        let next=step(&routes.table,routes.identity_queries(),&|raw|routes.resolve_redirect(raw),router);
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
