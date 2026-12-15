"""Borrow fields of the engine-owned epoch. Only K selects rows and actions."""

def install(code,body):
    place_slot='''
        let session=self.session.as_ref()?;
        let reader=session.reader();
        let pack=|id:exact_core::SlotId| u64::from(id.slot)|(u64::from(id.generation)<<32);
        let number=self.view.numbers.id(node);
        let mut dst=[0];
        let mut status=fields_bindings::ce_fields_slot(true,number.is_some(),
            number.map_or(0,pack),false,false,0,&mut dst).unwrap();
        if status==3 {
            let resolved=reader.resolve(node);
            status=fields_bindings::ce_fields_slot(true,false,0,true,
                resolved.is_some(),resolved.map_or(0,pack),&mut dst).unwrap();
        }
        if status!=0 {return None;}
        let id=exact_core::SlotId{slot:dst[0] as u32,generation:(dst[0]>>32) as u32};
'''
    code=body(code,'properties(',place_slot+'''
        Some(reader.get(id)?.properties)''')
    code=body(code,'journal_lines(','''
        let lines=self.session.as_ref().map_or(&[][..],|s|s.journal());
        let indices:Vec<u32>=(0..u32::try_from(lines.len()).unwrap()).collect();
        let mut order=vec![0;indices.len()];
        let n=fields_bindings::ce_journal_lines(self.session.is_some(),&indices,&mut order).unwrap();
        order[..n as usize].iter().map(|&i|lines[i as usize].clone()).collect()''')
    code=body(code,'retained_strings(','''
        use exact_core::scene_delta::StringProperty::*;
        let keys=[TestId,SemanticTag,NavigationKey,NavigationBack,Label,Value,RoleTokens,
            NavigationBar,NavigationScroll,Id,ImageSource,Href,Placeholder];
        let props=self.properties(node);
        let tokens=keys.map(|k|props.as_ref().and_then(|p|p.string(k)).map_or(0,|_|k as u32+1));
        let requested:Vec<_>=fields.iter().map(|&k|k as u32).collect();
        let mut order=vec![0;fields.len()];
        let status=fields_bindings::ce_retained_strings(props.is_some(),&tokens,&requested,&mut order).unwrap();
        if status==16 {return Err(exact_core::CoreFault::StaleSlot);}
        assert_eq!(status,0);
        let props=props.unwrap();
        order.into_iter().map(|i|if i==0 {Ok(None)} else {props.owned(keys[i as usize-1])}).collect()''')
    code=body(code,'place(',place_slot+'''
        let core=session.core();
        let site=self.view.sites.site(core,id);
        let key=core.repeated_row(id).and_then(|r|match r.fields().first(){
            Some(exact_core::keyed::Scalar::Utf8(k))=>Some(k.clone()),_=>None});
        let mut row=[0;2];
        let status=fields_bindings::ce_place(site.is_some(),site.map_or(0,|(_,s)|s.declaration),
            1,key.is_some(),&mut row).unwrap();
        if status!=0 {return None;}
        Some((row[0],if row[1]==0 {None} else {key}))''')
    code=body(code,'windowed_children(','''
        let Some(session)=self.session.as_ref() else {return Vec::new()};
        let core=session.core();
        let reader=core.reader();
        nodes.iter().filter_map(|&node| {
            let id=self.view.numbers.id(node);
            let site=id.and_then(|i|self.view.sites.site(core,i));
            let parent=id.and_then(|i|reader.get(i)).and_then(|r|r.layout).and_then(|l|l.parent);
            let list=parent.and_then(|i|self.view.numbers.held(i));
            let key=id.and_then(|i|core.repeated_row(i)).and_then(|row|match row.fields().first(){
                Some(exact_core::keyed::Scalar::Utf8(s))=>Some(s.clone()), _=>None});
            let mask=u32::from(id.is_some())|(u32::from(site.is_some())<<1)|
                (u32::from(parent.is_some())<<2)|(u32::from(list.is_some())<<3)|(u32::from(key.is_some())<<4);
            let bytes=key.as_deref().unwrap_or_default();
            let mut out=[0;4];
            let status=fields_bindings::ce_windowed_children(node,mask,site.map_or(0,|(_,s)|s.declaration),
                list.unwrap_or_default(),bytes.as_bytes(),&mut out).unwrap();
            if status!=0 {return None;}
            // A gap is one-based. Zero signals a wrapped usize addition.
            if cfg!(debug_assertions) && out[2]==1 && out[3]==0 { panic!("attempt to add with overflow"); }
            Some((out[0] as u32,out[1] as u32,if out[2]==1 {Err(out[3] as usize)}
                else {Ok(bytes[out[3] as usize..].to_owned())}))
        }).collect()''')
    code=body(code,'target_prop(','''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=properties.carried()?;
    let raw=set.get(PropId::Target as u16);
    let target=match raw {Some(Value::Str(s))=>s.try_string().ok(),_=>None};
    #[cfg(all(exact_native,exact_host_appkit))]
    let keys=shortcut_prop(properties).unwrap_or_default();
    #[cfg(not(all(exact_native,exact_host_appkit)))]
    let keys=String::new();
    match fields_bindings::ce_target_prop(cfg!(all(exact_native,exact_host_appkit)),
        raw.is_some(),target.is_some(),keys.as_bytes()).unwrap() {
        1=>target,2=>Some("settings".into()),_=>None
    }''')
    code=body(code,'control_type_of<','''
    use exact_core::scene_delta::columns::Value;
    let row=session.reader().get(id)?;
    let set=row.properties.carried();
    let authored=match set.as_ref().and_then(|s|s.get(exact_core_plan::vocab::PropId::Type as u16)) {
        Some(Value::Str(s))=>s.try_string().ok(),_=>None
    };
    match fields_bindings::ce_control_type_of(true,u32::from(authored.is_some()),2).unwrap() {
        1=>authored,2=>sites.site(session.core(),id).and_then(|(_,s)|s.control(plan).map(str::to_owned)),_=>None
    }''')
    code=body(code,'dialog_command_of<','''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=session.reader().get(id)?.properties.carried()?;
    let read=|id|match set.get(id) {Some(Value::Str(s))=>s.try_string().ok(),_=>None};
    let cmd=read(PropId::Command as u16)?;
    let target=read(PropId::Commandfor as u16)?;
    fields_bindings::ce_dialog_command_of(cmd.as_bytes(),target.as_bytes()).unwrap().then_some((cmd,target))''')
    return body(code,'run_dialog_command_button<','''
    use exact_engine_api::Verdict;
    let reader=session.reader();
    let mut bytes=Vec::new();
    let mut ids=Vec::new();
    for i in 0..reader.len() {
        if let Some(text)=reader.node_at(i).and_then(|r|r.properties.string(exact_core::scene_delta::StringProperty::Id)) {
            text.with_str(|s|{
                ids.extend([bytes.len() as u32,s.len() as u32]);
                bytes.extend_from_slice(s.as_bytes());
            });
        }
    }
    match fields_bindings::ce_fields_dialog_target(command.as_bytes(),target_id.as_bytes(),&bytes,&ids).unwrap(){
        1=>{session.open_modal(target_id);Verdict::Accepted}
        2=>{session.close_modal(target_id);Verdict::Accepted}
        _=>Verdict::CommitRefused,
    }''')
