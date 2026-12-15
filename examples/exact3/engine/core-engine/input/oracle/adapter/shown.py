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
    text=text.replace('Opcode, Operand, ','').replace('std::collections::BTreeMap<u32, (u32, u32, Option<String>)>,','Vec<u32>,\n    #[cfg(exact_native)]\n    pool: Vec<u8>,')
    text=text.replace('composing: Default::default(),','composing: Vec::new(),\n            #[cfg(exact_native)]\n            pool: Vec::new(),')
    text=text.replace('self.held_text,self.composing.len() as u32','self.held_text,self.composing.len() as u32/4')
    text=span(text,'        for (&node, (generation','        retired\n','''
        for row in self.composing.chunks_exact(4){
            #[cfg(all(test,debug_assertions))]
            {self.held_visits+=1;}
            let node=row[0];
            let live=session.shown_target(numbers,node,row[1]).is_some();
            match input_k::ce_input_hold_action(live,row[3]!=0).unwrap(){
                0=>retired.push(node),
                1=>{
                    let at=row[3] as usize-1;
                    let len=u32::from_le_bytes(self.pool[at..at+4].try_into().unwrap()) as usize;
                    let text=core::str::from_utf8(&self.pool[at+4..at+4+len]).unwrap();
                    publication::insert(&mut tables.sides,Text::new(node),text.to_owned());
                }
                _=>{tables.sides.texts.remove(&u64::from(node));}
            }
        }''')
    text=body(text,'retire','''
        self.ce_release(&retired);
        self.held_text=!self.composing.is_empty();
    }
    #[cfg(exact_native)]
    fn ce_release(&mut self,retired:&[u32]){
        let used=input_k::ce_input_release(&mut self.composing,&mut self.pool,retired).unwrap();
        self.composing.truncate(used as u32 as usize);
        self.pool.truncate((used>>32) as usize);''')
    text=body(text,'is_literal','''
    let mut queue=Vec::new();
    let mut index=0;
    let mut body=code;
    loop {
        let n=queue.len();
        queue.resize(n+body.len()/5,0);
        let count=input_k::ce_input_literal(body,&mut queue,n as u32).unwrap();
        if count>=u32::MAX-1{return false}
        queue.truncate(count as usize);
        if index==queue.len(){return true}
        let Some(row)=plan.unsettled_body(queue[index]) else {return false};
        body=plan.code(row.body);
        index+=1;
    }''','')
    return text
