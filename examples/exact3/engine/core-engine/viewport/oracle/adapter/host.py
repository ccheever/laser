def patch(code,replace,section):
    code=replace(code,'set_text_scale','''
        let previous=self.host.text_scale.get();
        let request=k::ce_set_text_scale(previous.to_bits(),scale.to_bits(),self.session.is_some()).unwrap();
        if request==32 {self.drain();}
        else if request!=0 {return verdict(request)}
        self.host.text_scale.set(scale);
        if let Some(session)=&mut self.session {
            let mut selected=[0];
            let v=k::ce_viewport_remeasure(session.remeasure_text().is_ok(),previous.to_bits(),scale.to_bits(),&mut selected).unwrap();
            self.host.text_scale.set(f32::from_bits(selected[0]));
            if v==0 {self.view.status.changed(true);}
            return verdict(v)
        }
        Verdict::Accepted''')
    code=replace(code,'viewport_layout_pass','k::ce_viewport_layout_pass(self.session.is_some(),self.session.as_ref().map_or(0,|s|s.reader().epoch())).unwrap()')
    code=section(code,'    const KEPT: usize = 4;', '\n}', '''
    let target=k::ce_release_room(list.len() as u64,list.capacity() as u64).unwrap();
    if target!=0 {list.shrink_to(target as _);}''')
    code=replace(code,'layout_refusal','''
    let fix=match k::ce_layout_refusal(key as _,key.key().as_bytes()).unwrap(){
        0=>LayoutRefusalKey::Node.fix(),
        1=>LayoutRefusalKey::GridTrackLimit.fix(),
        2=>LayoutRefusalKey::FontRange.fix(),
        _=>unreachable!()
    };
    Refusal{reason:Reason::Table,detail:key.key().into(),fix}''','')
    code=replace(code,'after','''
    match k::ce_viewport_after(first.is_some(),then.is_some()).unwrap(){
        0=>None,1=>first,2=>then,3=>{
            let mut a=first.unwrap();
            let mut b=then.unwrap();
            Some(Box::new(move||match k::ce_viewport_poll(a()).unwrap(){
                2=>b(),_=>false
            }))
        }
        _=>unreachable!()
    }''','')
    code=replace(code,'apply','''
        let tag=matches!(self,Self::Attach(_)) as u32;
        match (k::ce_viewport_apply(&[tag,1,1]).unwrap(),self){
            (1,Self::Override(make))=>inputs.driver_instance=Some(make()),
            (2,Self::Attach(make))=>inputs.shaper_attach=Some(make()),
            _=>unreachable!()
        }''')
    for name,value,tag in [('layout_factory','Override(factory)',0),('shaper_attach','Attach(attach)',1)]:
        code=replace(code,'set_tier2_'+name,f'''
        let mut row=[0;3];
        assert!(k::ce_set_tier2_{name}(1,1,&mut row).unwrap());
        assert_eq!(row,[{tag},1,1]);
        self.host.tier2_driver=Some(Tier2DriverHook::{value});
        self.host.tier2_handle=Some(host_handle);''')
    code=replace(code,'tier2_host_handle','''
        let grant=k::ce_tier2_host_handle(&[0,0,self.host.tier2_handle.is_some() as _]).unwrap();
        self.host.tier2_handle.as_deref().filter(|_|grant!=0)''')
    code=section(code,'    #[cfg(exact_tier2_text)]\n    pub fn set_layout_env_revision','    /// The work counted', '''
    pub fn set_layout_env_revision(&mut self,rev:u64) {
        let mask=k::ce_set_layout_env_revision(self.session.is_some(),cfg!(exact_tier2_text)).unwrap();
        if mask&1!=0 {self.session.as_mut().unwrap().set_layout_env_revision(rev);}
        #[cfg(exact_tier2_text)]
        if mask&2!=0 {self.view.status.force_whole_projection();}
    }''')
    code=replace(code,'table_work','''
        if k::ce_table_work(self.session.is_some()).unwrap()==0 {return None}
        Some(self.session.as_ref().unwrap().core().table_work().read())''')
    return replace(code,'work','''
        if k::ce_work(self.session.is_some()).unwrap()==0 {return None}
        let core=self.session.as_ref().unwrap().core();
        Some((core.counters(),core.layout_counters(),core.demand_counters()))''')
