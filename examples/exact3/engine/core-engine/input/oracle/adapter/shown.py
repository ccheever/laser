def patch(text,body,span,part):
    text=span(text,'        if !self.receiver.captured {','                if *submit != target','''
        #[cfg(exact_native)]
        let (submit_enabled,key,hover)=(self.view.sites.submit,self.view.key_receiver_installed,self.view.sites.hover);
        #[cfg(not(exact_native))]
        let (submit_enabled,key,hover)=(false,false,false);
        let (kind,size)=match &event{
            #[cfg(exact_native)]
            Event::Native{kind,value,..}=>(*kind as u32,value.len() as u64),
            _=>(0,0),
        };
        let op=input_k::ce_dispatch_published_shown(self.receiver.captured,!self.queue.is_empty(),
            crate::input::ce_tag(&event),kind,submit_enabled,key,hover,size).unwrap();
        if op<32{return Verdict::ALL[op as usize]}
        #[cfg(exact_native)]
        match &event {
            Event::Submit{target:submit}=>{''','fn dispatch_published_shown(')
    text=span(text,'                if *kind == exact_scene::NativeEvent::Key','                    if let Some(verdict) =','                if op==33 {','fn dispatch_published_shown(')
    text=span(text,'        if !self.receiver.captured {','        self.push_input(','''
        let (input,secure)=input.into_parts();
        #[cfg(exact_native)]
        let submit=self.view.sites.submit;
        #[cfg(not(exact_native))]
        let submit=false;
        let (kind,request,size,composition,r,g)=match &input{
            #[cfg(exact_native)]
            Event::Native{kind,request,value,..}=>(*kind as u32,*request,value.len() as u64,false,0,0),
            Event::Observed{record,..}=>(0,0,0,record.kind==exact_scene::Observed::Composition as u32,
                record.revision,record.node_generation),
            _=>(0,0,0,false,0,0),
        };
        let event=match input_k::ce_post_shown(self.receiver.captured,crate::input::ce_tag(&input),
            kind,submit,request,size,composition,revision,r,generation,g).unwrap(){
            32=>Event::Shown{revision,generation,input:Box::new(input)},
            33=>input,
            code=>return Verdict::ALL[code as usize],
        };''','fn queue_shown(')
    text=span(text,'        if check_disabled &&','\n    }','''
        input_k::ce_input_live_native(true,self.view.slot_disabled(&reader,id),check_disabled,
            self.view.slot_inert(&reader,id)).unwrap().then_some(id)''','fn live_native_slot(')
    text=span(text,'        if self.view.slot_disabled','\n    }','''
        let row=reader.get(id);
        let blocked=self.view.slot_disabled(&reader,id)||self.view.slot_inert(&reader,id)||
            reader.extended(id).is_some_and(|ext|ext.interactive==Some(false))||row.is_none();
        let dest=row.and_then(|r|r.properties.owned(exact_core::scene_delta::StringProperty::Href)
            .ok().flatten()).unwrap_or_default();
        match input_k::ce_live_external_href(blocked,dest.as_bytes()).unwrap(){
            0=>ExternalHrefOutcome::External(dest),1=>ExternalHrefOutcome::Blocked,_=>ExternalHrefOutcome::NotExternal,
        }''','fn live_external_href(')
    text=span(text,'    let mut preview =','    if sites.field_policy','','fn native_flags')
    text=span(text,'    if site.declaration !=','\n}', '''
    if site.declaration==exact_core_plan::lists::VIEW {return (flags,[0;3])}
    let node=sites.plan.node(NodesId(site.declaration));
    #[cfg(exact_host_appkit)]
    let suppress=exact_core_plan::suppress_focus_ring::<SELECT>(&sites.plan,&node);
    #[cfg(not(exact_host_appkit))]
    let suppress=false;
    let handlers:Vec<_>=node.handlers.iter().map(|id|sites.plan.handler(id).event as u32).collect();
    let v=input_k::ce_input_native_flags(flags,site.node_type==NodeType::View as u8,
        sites.hover,cfg!(exact_host_appkit),suppress,&handlers).unwrap();
    (v as u32,[32,33,34].map(|i|((v>>i)&1u64) as u32))''','fn native_flags')
    text=span(text,'    let mut flags = flag::FIELDPOLICY','\n}', '''
    let literal=node.bindings.iter().map(|id|plan.binding(id))
        .find(|b|b.kind==BindingKind::Prop&&b.id==PropId::Value as u16)
        .map_or(0,|b|if is_literal(plan,plan.code(b.expr)){1}else{2});
    let editable=match props.flag(PropId::Editable as u16){None=>0,Some(true)=>1,Some(false)=>2};
    let handlers:Vec<_>=node.handlers.iter().map(|id|plan.handler(id).event as u32).collect();
    input_k::ce_input_field_flags(literal,editable,&handlers,submit,site.node_type==NodeType::TextInput as u8).unwrap()''')
    return text

def storage(text,body,span,part):
    text=text.replace('Opcode, Operand, ','')
    text=span(text,'    held_text: bool,','\n}', '    composing: core::cell::RefCell<input_k::holds::host::Session>,')
    text=span(text,'            held_text: false,','        }','''
            composing: {
                let mut holds=input_k::holds::host::Session::new(1).unwrap();
                holds.create(0).unwrap();
                core::cell::RefCell::new(holds)
            },''')
    text=span(text,'        for (&node, (generation','        retired\n','''
        let holds=self.composing.get_mut();
        for index in 0..holds.count(0).unwrap(){
            #[cfg(all(test,debug_assertions))]
            {self.held_visits+=1;}
            let key=holds.identity(0,index).unwrap();
            let node=key as u32;
            let live=session.shown_target(numbers,node,(key>>32) as u32).is_some();
            let size=holds.size_at(0,index).unwrap();
            match input_k::ce_input_hold_action(live,size!=0).unwrap(){
                0=>retired.push(node),
                1=>{
                    let mut bytes=vec![0;size as usize-1];
                    assert!(holds.read_text(0,index,&mut bytes).unwrap());
                    publication::insert(&mut tables.sides,Text::new(node),String::from_utf8(bytes).unwrap());
                }
                _=>{tables.sides.texts.remove(&u64::from(node));}
            }
        }''')
    text=body(text,'retire','        assert!(self.composing.get_mut().release(0,&retired,true).unwrap());')
    text=body(text,'is_literal','''
    let mut derives=Vec::with_capacity(plan.derives.len()*3);
    for row in plan.derives.iter(){
        derives.extend([row.body.offset,row.body.len,u32::from(row.unsettled)]);
    }
    input_k::ce_input_is_literal(code,&plan.code,&derives).unwrap()''','')
    text=span(text,'        let mut path = Vec::new();','            let verdict = self.deliver_key(slot','''
        let mut slots=Vec::new();
        let mut flags=Vec::new();
        reader.ancestor(id,|slot|{
            #[cfg(not(exact_core_no_std))]
            let dialog=self.view.numbers.held(slot).is_some_and(|n|self.view.dialogs.presented.contains(&n));
            #[cfg(exact_core_no_std)]
            let dialog=false;
            slots.push(slot);
            flags.push(u8::from(session.handler(slot,EventKind::Keycapture).is_some())
                |(u8::from(self.view.slot_disabled(&reader,slot))<<1)
                |(u8::from(dialog)<<2)|(u8::from(self.view.is_active_modal_slot(Some(&reader),slot))<<3));
            false
        });
        let mut path=vec![0;slots.len()];
        let n=input_k::ce_input_captures(&flags,&mut path).unwrap();
        if n==0 {return self.deliver_key(id,EventKind::Key,event,writes)}
        for &idx in &path[..n as usize] {
            let slot=slots[idx as usize];''','fn dispatch_captured_key(')
    text=span(text,'                && self\n                    .receiver\n                    .refused','                && scene.item(t.node)','                && !input_k::ce_input_refused(&self.receiver.refused,target.revision).unwrap()')
    return text
