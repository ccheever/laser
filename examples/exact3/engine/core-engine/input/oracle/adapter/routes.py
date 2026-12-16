def patch(text,body,span,part):
    text=body(text,'mask','''
    let mut bytes=[0;11];
    let op=input_k::ce_input_mask(ce_tag(event),&mut bytes).unwrap();
    match (op,event) {
        (2,Event::Text{text,..})=>text.clear(),
        (1,Event::Shown{input,..})=>mask(input,&mut []),
        (3,Event::Observed{record,value})=>{
            record.value_offset=0;
            record.value_count=0;
            value.clear();
        }
        #[cfg(exact_native)]
        (2,Event::Native{value,..})=>value.clear(),
        _=>{}
    }
    for write in writes {write.value=core::str::from_utf8(&bytes).unwrap().into()}''','')
    text=span(text,'            Event::Native {','            Event::Submit {','''
            Event::Native{kind,request,value,..}=>{
                let parsed=*kind!=exact_scene::NativeEvent::ReorderDrop || ce_reorder_parse(value).is_some();
                let result=input_k::ce_input_posting(*kind as u32,value.len() as u64,*request,
                    self.view.key_receiver_installed,self.view.sites.hover,parsed).unwrap();
                (result!=0).then(||Verdict::ALL[result as usize])
            }
            #[cfg(exact_native)]''','fn refused_at_posting(')
    text=body(text,'navigable','''
        let id=self.displayed(target,|scene,t|{
            let item=scene.item(t.node);
            input_k::ce_input_navigable(kind as u32,t.revision,scene.header.revision,item.is_some(),
                t.generation,item.as_ref().map_or(0,|i|i.node.generation),
                item.as_ref().is_some_and(|i|i.node.flags & exact_scene::flag::DISABLED!=0),
                item.as_ref().is_some_and(|i|i.node.kind==Kind::NativeView as u32),
                self.receiver.refused.contains(target.revision),scene.inert(t.node),
                item.is_some_and(|i|i.node.kind==Kind::Field as u32),scene.accepts_target(t)).unwrap()
        })?;
        let handler=match kind {
            exact_scene::NativeEvent::DragEnd=>exact_plan::EventKind::Dragend,
            exact_scene::NativeEvent::LocalLeave=>exact_plan::EventKind::Dragleave,
            _=>return Some(id),
        };
        self.session.as_ref()?.handler(id,handler)?;
        Some(id)''')
    text=span(text,'        if self.view.status.recovering()', '            let tables = self.view.sites.project','''
        if !self.view.valid_input(){return None}
        let op=input_k::ce_input_displayed(true,self.view.status.recovering(),accepts(&self.view.scene.snapshot(),&target),
            self.view.status.dirty(),self.plan.router.is_some()).unwrap();
        if op==0{return None}
        if op==2 {''','fn displayed(')
    text=span(text,'        let Some(session) = &mut self.session else {','        match event {','''
        #[cfg(all(exact_native,not(exact_core_no_std)))]
        let guards=self.view.sites.back_guards;
        #[cfg(not(all(exact_native,not(exact_core_no_std))))]
        let guards=false;
        let (observed,generation)=match event{Event::Observed{record,..}=>(record.session,record.generation),_=>(0,0)};
        let op=input_k::ce_dispatch(ce_tag(event),self.session.is_some(),self.plan.router.is_some(),guards,
            self.view.scene.session(),observed,self.view.generation,generation).unwrap();
        if op<32{return Verdict::ALL[op as usize]}
        let session=self.session.as_mut().unwrap();''','fn dispatch(')
    for line in ['Event::Back','Event::DismissModal { .. }']:
        text=text.replace('            '+line+' if self.plan.router.is_none() => Verdict::Accepted,','')
    text=text.replace('Event::Back if self.view.sites.back_guards','Event::Back if op==42')
    text=span(text,'            Event::Shown { .. } => Verdict::Dropped,','            Event::Observed { record, value } =>','            Event::Shown{..}=>unreachable!(),','fn dispatch(')
    text=span(text,'        if record_arg() {','\n    }','''
        let first=record_arg();
        match input_k::ce_input_key_args(true,first,record_arg()).unwrap(){
            1=>self.deliver_action(id,kind,Some(record),writes),
            2=>self.deliver_action_args(id,kind,&[Value::str(&key),record],writes),
            _=>self.deliver_action(id,kind,Some(Value::str(&key)),writes),
        }''','fn deliver_key(')
    text=span(text,'        let Some(id) = self.live_native_slot(target, kind ==', '                let mut prior_commands', '''
        let op=input_k::ce_input_dialog_action(kind as u32).unwrap();
        if op==255 {return Verdict::Dropped}
        let Some(id)=self.live_native_slot(target,op&256!=0) else{return Verdict::Dropped};
        let event=exact_plan::EventKind::from_wire(op as u8).unwrap();
        let session=self.session.as_mut().expect("displayed document");
        let has=session.handler(id,event).is_some();
        let (verdict,allowed)=if op&512==0 {
            let verdict=if has {self.deliver_action(id,event,None,writes)} else {Verdict::Accepted};
            (verdict,false)
        } else {''','fn dispatch_native_dialog(')
    for start,end,request,allowed in [
        ('                if verdict == Verdict::Accepted {','                verdict\n            }','*request','0'),
        ('                (verdict, allowed)','        verdict\n    }','request','u32::from(allowed)')]:
        prefix='                (verdict,allowed)\n        };' if request=='request' else ''
        text=span(text,start,end,prefix+f'''
        let mut words=[0;3];
        if input_k::ce_input_record_decision(verdict as u32,{request},target.node,
            target.generation,{allowed},&mut words).unwrap(){{
            self.view.native_decision=exact_scene::NativeDecision::new(
                words[0],words[1] as u32,(words[1]>>32) as u32,words[2] as u32);
        }}''','fn dispatch_native_dialog(' if prefix else 'kind: exact_scene::NativeEvent::Navigate,')
    text=span(text,'                let mut allowed = !dialog_cmds_added;', '                if !prior_commands.is_empty()', '''
                let commands=session.drain_commands();
                let tags:Vec<u8>=commands.iter().map(|c|u8::from(input_k::ce_input_haptic(c.0.as_bytes()).unwrap())).collect();
                let mut keep=vec![u32::MAX;tags.len()];
                let allowed=input_k::ce_input_dialog(2,dialog_cmds_added,&tags,&mut keep).unwrap()!=0;
                let mut next=keep.into_iter().peekable();
                for (i,c) in commands.into_iter().enumerate(){
                    if next.peek()==Some(&(i as u32)){prior_commands.push(c);next.next();}
                }''')
    text=span(text,'                let event_kind = match *kind {','                let payload = match event_kind {','''
                let session=self.session.as_ref().unwrap();
                let site=self.view.sites.site(session.core(),id);
                let node=site.as_ref().map(|s|s.0);
                let event=|has|input_k::ce_input_native(*kind as u32,true,has,node==Some(Kind::Field),
                    site.as_ref().is_some_and(|(_,s)|s.node_type==exact_core_plan::vocab::NodeType::Image as u8),
                    node==Some(Kind::NativeView),true,true).unwrap();
                let op=event(true);
                if op<32{return Verdict::ALL[op as usize]}
                let event_kind=exact_plan::EventKind::from_wire((op-32) as u8).unwrap();
                if session.handler(id,event_kind).is_none(){return Verdict::ALL[event(false) as usize]}''','| exact_scene::NativeEvent::ImageError')
    return text+'\n'+part('event')

def commit(text,body,span,part):
    for name in ['deliver_control_event','deliver_action_args','deliver_action']:
        text=span(text,'        let mut did_route_change = false;', '\n    }','        self.ce_publish_action(false,id,changed,writes)','fn '+name+'(')
    text=text.replace('    fn open_link_target(',part('delivery')+'\n    fn open_link_target(')
    text=span(text,'        let named = cfg!(exact_host_appkit)','            Some((Some(format!("exact:window:','''
        let mode=input_k::ce_input_link(cfg!(exact_host_appkit),
            exact_core_plan::native_tables::appkit_window_name(link_target),url.as_bytes(),link_target.as_bytes()).unwrap();
        if mode==0{return None}
        let session=self.session.as_ref()?;
        let reuse_override=match mode{4=>Some(true),5=>None,_=>Some(false)};
        let resolved=if mode==1 {''','fn open_link_target(')
    text=text.replace('} else if link_target.starts_with("_exact_") {','} else if mode>=3 {')
    text=text.replace('reuse_override.unwrap_or_else(|| key.is_some())','input_k::ce_input_reuse(reuse_override.is_some(),reuse_override.unwrap_or(false),key.is_some()).unwrap()')
    text=text.replace('        if did_route_change {','''
        let effects=input_k::ce_input_window_effects(did_route_change,did_reset,!self.plan.route_guards.is_empty()).unwrap();
        if effects&1!=0 {''')
    text=text.replace('if did_reset && !self.plan.route_guards.is_empty() {','if effects&2!=0 {')
    text=text.replace('return Verdict::CommitRefused;', 'return Verdict::ALL[input_k::ce_input_delivery(true,&[],false,0,false,false,&mut [0;3]).unwrap() as usize];')
    text=text.replace('format!("exact:window:{link_target}")','Self::ce_named(false,link_target)')
    text=text.replace('name == "scrollIntoView" && n == 7','input_k::ce_input_seek(name.as_bytes(),n as u32).unwrap()')
    return text
