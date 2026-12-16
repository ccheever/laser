    pub fn set_window_focus(&mut self,focused:bool)->Verdict {
        let p=self.host.facts.as_ref().and_then(|f| f.window_page).unwrap_or_default();
        self.ce_page(ce_bindings::ce_set_window_focus(true,focused,p.persisted,p.restores.into()).unwrap())
    }
    pub fn set_window_page(&mut self,focused:bool,kept:bool,restores:u16)->Verdict {
        self.ce_page(ce_bindings::ce_set_window_page(true,focused,kept,restores.into()).unwrap())
    }
    fn ce_page(&mut self,bits:u32)->Verdict{
        let current=self.host.facts.as_ref().and_then(|f| f.window_page).unwrap_or_default();
        let page=exact_plan::page::Page{has_focus: bits&1!=0,hidden:bits&2!=0,persisted:bits&4!=0,restores:(bits>>16) as u16,..current};
        let request=ce_bindings::ce_data_page_request(bits,current.has_focus,current.hidden,
            current.persisted,current.restores.into(),self.session.is_some()).unwrap();
        let (seen,c)=match request {
            0=>return Verdict::Accepted,
            1=>(true,ce_completion(self.session.as_mut().unwrap().set_window_page(page))),
            2=>(self.plan.resources.iter().any(|r|exact_core_plan::host_facts::reads_window(&self.plan,r,Some((current,page)))),0),
            _=>panic!("invalid K page request"),
        };
        match ce_bindings::ce_update_host_facts(true,seen,c).unwrap(){
            op @ (44|45)=>{
                self.host.facts.get_or_insert_with(Default::default).window_page=Some(page);
                if op==45{self.view.status.changed(false);}
                Verdict::Accepted
            }
            v=>Verdict::ALL[v as usize]
        }
    }

    pub fn update_host_facts(&mut self,update:impl FnOnce(&mut exact_core_plan::host_facts::HostFacts))->Verdict{
        let host=self.host.facts.as_deref();
        let session=self.session.as_ref().and_then(|s|s.host_facts());
        let mut next=match ce_bindings::ce_data_fact_source(host.is_some(),session.is_some()).unwrap(){
            0=>host.unwrap().clone(),1=>session.unwrap().clone(),_=>Default::default()
        };
        let mut job=ce_bindings::ce_facts_start(1,2,if self.session.is_some(){3}else{0}).unwrap();
        match ce_bindings::ce_data_host_request(&mut job).unwrap(){
            1=>update(&mut next),
            _=>return Verdict::CommitRefused,
        }
        let c=match ce_bindings::ce_data_host_updated(&mut job,2).unwrap(){
            0=>0,
            3=>ce_completion(self.session.as_mut().unwrap().update_host_facts(next.clone())),
            _=>return Verdict::CommitRefused,
        };
        match ce_bindings::ce_data_host_commit(&mut job,2,c).unwrap(){
            op @ (44|45)=>{
                self.host.facts=Some(Box::new(next));
                if op==45{self.view.status.changed(false);}
                Verdict::Accepted
            }
            // Only a completed K publication can accept the candidate.
            _=>Verdict::CommitRefused
        }
    }

    pub fn set_surface_record(&mut self,name:&str,json:Option<&str>)->Verdict{
        let mut reads=0;
        let mut valid=0;
        loop {
            let code=ce_bindings::ce_set_surface_record(true,json.is_some(),json.map_or(0,|s|s.len() as u64),reads,valid).unwrap();
            match code{
                40=>reads=if exact_core_plan::host_facts::plan_reads_surface(&self.plan,name){1}else{2},
                41=>valid=if exact_core_plan::host_facts::validate_surface_record(&self.plan,name,json.unwrap()){1}else{2},
                42=>return self.update_host_facts(|f|{f.surfaces.insert(name.into(),json.unwrap().into());}),
                43=>return self.update_host_facts(|f|{f.surfaces.remove(name);}),
                v=>return Verdict::ALL[v as usize]
            }
        }
    }

    pub fn set_time(&mut self,epoch_at_zero:f64,utc_offset:f64)->Verdict{
        let v=ce_bindings::ce_set_time(epoch_at_zero.to_bits(),utc_offset.to_bits()).unwrap();
        if v!=0{return Verdict::ALL[v as usize]}
        self.update_host_facts(|f|{f.epoch_at_zero=epoch_at_zero;f.utc_offset=utc_offset;})
    }
    pub fn set_place(&mut self,locale:&str,format_locale:&str,time_zone:&str,seed:f64)->Verdict{
        let v=ce_bindings::ce_set_place(seed.to_bits()).unwrap();
        if v!=0{return Verdict::ALL[v as usize]}
        self.update_host_facts(|f|{
            f.locale=locale.into(); f.format_locale=format_locale.into();
            f.resolved_locale=locale.into(); f.time_zone=time_zone.into(); f.seed=seed;
        })
    }
    pub fn set_delivery(&mut self,delivery:exact_core_plan::host_facts::DeliveryFacts)->Verdict{
        self.update_host_facts(|facts|facts.delivery=delivery)
    }
    pub fn set_activities(&mut self,linked:bool,json:Option<&str>)->Verdict{
        let flags=ce_bindings::ce_set_activities(linked,json.is_some()).unwrap();
        self.update_host_facts(|f|{
            f.activities_linked=flags&1!=0;
            f.activities_json=(flags&2!=0).then(||json.unwrap().into());
        })
    }
}
fn ce_completion<E>(r:Result<bool,E>)->u32{
    match r{Ok(false)=>1,Ok(true)=>2,Err(_)=>3}
}
