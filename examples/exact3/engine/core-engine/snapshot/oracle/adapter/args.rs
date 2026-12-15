        use snapshot_abi::harness::{ce_snapshot_begin_turn,ce_snapshot_finish_turn};
        let selected = self.session.as_ref().and_then(|s| self.view.numbers.resolve(&s.reader(),node));
        let mut turn=[0;5];
        let mut status=ce_snapshot_begin_turn(&mut turn,0,self.session.is_some(),selected.is_some()).unwrap();
        let mut sample=None;
        let mut commit=None;
        let mut detail=None;
        while status==3 {
            let [serial,op,routed,_,_]=turn;
            let mut changed=false;
            match op {
                1=>sample=self.sample_turn_clock(),
                2=>{
                    let session=self.session.as_mut().ok_or("session ended")?;
                    match session.dispatch_at_args(selected.unwrap(),kind,args,sample) {
                        Ok(ids)=>changed=self.plan.router.is_some_and(|s|ids.contains(&s)),
                        Err(e)=>detail=Some(format!("{e:?}")),
                    }
                }
                3=>{routing::reproject::<DATA, ROUTES, SELECT>(
                    &self.plan,self.session.as_mut().unwrap(),self.window.split_geometry(),
                    &mut self.url,&mut self.view.entries,&self.view.covered);},
                4=>commit=Some(Self::collect_window_commit(self.session.as_mut().unwrap(),
                    self.window.webpage_origin.as_deref())),
                5=>self.view.status.changed(routed!=0),
                6=>{
                    let (reset,opened)=commit.take().unwrap();
                    self.apply_window_commit(routed!=0,reset,opened);
                }
                _=>unreachable!()
            }
            status=ce_snapshot_finish_turn(&mut turn,serial,op,u32::from(detail.is_some()),ROUTES,changed,false).unwrap();
        }
        match turn[3] {
            0=>Ok(()),
            1=>Err("session ended".into()),
            2=>Err(format!("unknown node {node}")),
            7=>Err(detail.unwrap()),
            _=>unreachable!()
        }
