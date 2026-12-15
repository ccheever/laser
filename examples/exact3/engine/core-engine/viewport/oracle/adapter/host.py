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
    from .install import part
    code=replace(code,'after',part('retire'),'')
    hook=code.index('#[cfg(exact_tier2_text)]\npub(super) enum Tier2DriverHook')
    code=code[:hook]+part('effects')+code[code.index('impl<const DATA:',hook):]
    for name,grant,factory,attach in [('layout_factory',1,'Some(factory)','None'),('shaper_attach',2,'None','Some(attach)')]:
        code=replace(code,'set_tier2_'+name,f'''
        let mut grants=[0;3];
        assert!(k::ce_set_tier2_{name}({grant},3,&mut grants).unwrap());
        self.host.tier2_driver=Some(Tier2DriverHook{{
            grants,exchange:Exchange::default(),factory:{factory},attach:{attach}
        }});
        self.host.tier2_handle=Some(host_handle);''')
    code=replace(code,'tier2_host_handle','''
        let grants=&self.host.tier2_driver.as_ref()?.grants;
        match k::ce_tier2_host_handle(grants).unwrap(){
            3=>self.host.tier2_handle.as_deref(),_=>None
        }''')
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
