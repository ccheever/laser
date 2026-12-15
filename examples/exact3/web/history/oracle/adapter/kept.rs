
fn history_type(plan:&Plan,id:TypesId,depth:usize,seen:&BTreeMap<u32,[u8;32]>)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.types.len() as u32,id.0,depth as u32]);
    a.m.resize(3+plan.types.len(),0);
    a.m.push(seen.len() as u32);
    for (id,hash) in seen{a.m.extend([*id,a.data.len() as u32]);a.data.extend(hash);}
    for (i,t) in plan.types.iter().enumerate(){
        a.m[3+i]=a.m.len() as u32;
        a.m.push(t.kind as u32);
        a.text(plan.str(t.name));
        a.m.extend([plan.list_maximum(TypesId(i as u32)).map_or(0,|n|n.get()),t.elem.map_or(0,|e|e.0+1),t.fields.len]);
        for field in t.fields.iter(){
            let row=plan.field(field);
            a.text(plan.str(row.name));
            a.m.push(row.ty.0);
        }
    }
    a
}
fn history_paths(plan:&Plan,arm:ArmsId)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.nodes.len() as u32,plan.arms.len() as u32,
        plan.component_defs.len() as u32,plan.component_uses.len() as u32,plan.component_use_frames.len() as u32,arm.0]);
    let parent=|p:Option<exact_plan::NodesId>,arm:Option<ArmsId>|p.map(|p|p.0+1)
        .or_else(||arm.map(|a|a.0+1+plan.nodes.len() as u32)).unwrap_or(0);
    for n in plan.nodes.iter(){a.m.push(parent(n.parent,n.arm));}
    for arm in &plan.arms{
        let r=plan.region(arm.region);
        a.m.extend([arm.region.0,parent(r.parent,r.arm)]);
    }
    for def in plan.component_defs.iter(){a.m.push(def.arm.0);}
    for u in plan.component_uses.iter(){a.m.extend([u.def.0,parent(u.parent,u.arm)]);}
    for f in plan.component_use_frames.iter(){a.m.extend([f.slot_arm.map_or(0,|a|a.0+1),f.use_id.0]);}
    a
}
fn history_frame(plan:&Plan,paths:&[Vec<ArmsId>])->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.routes.len() as u32,Opcode::Eq as u32,Opcode::Ne as u32]);
    for r in &plan.routes{a.text(plan.str(r.name));}
    for path in paths{
        a.m.push(path.len() as u32);
        for &arm in path{
            let id=plan.arm(arm).region;
            let r=plan.region(id);
            let kind=match r.kind{RegionKind::Each=>1,RegionKind::When=>2,_=>0};
            let (depth,tab)=match entry_tabs(plan,id){
                Some(Some(t))=>(2,t.0),Some(None)=>(1,u32::MAX),None=>(0,u32::MAX)};
            let p=a.m.len();
            a.m.extend([id.0,kind,depth,tab,(r.arms.iter().next()==Some(arm)) as u32]);
            a.m.extend([u32::MAX;9]);
            let ops=instructions(plan.code(r.subject)).take(6).collect::<Result<Vec<_>,_>>();
            let mut text="";
            if let Ok(code)=ops{
                if code.len()==5{
                    for (i,op) in code.iter().take(3).enumerate(){
                        a.m[p+6+i*2]=op.op as u32;
                        a.m[p+7+i*2]=op.args[0] as u32;
                        if op.op==Opcode::LoadItem{
                            if let Some(outer)=r.arm{
                                a.m[p+5]=Scope::at_arm(plan,outer).frame_region(op.args[0]).map_or(u32::MAX,|i|i.0);
                            }
                        }
                        if op.op==Opcode::Str{text=plan.str(StrId(op.args[0] as u32));}
                    }
                    a.m[p+12]=code[3].op as u32;
                    a.m[p+13]=code[4].op as u32;
                }
            }
            a.text(text);
        }
    }
    a
}

fn history_add_key(a:&mut crate::history_input::Input,key:&SlotKey<'_>){
    a.text(key.1);
    a.m.extend([a.data.len() as u32,key.0.len() as u32]);
    a.data.extend(key.2);
    for name in &key.0 {a.text(name);}
}
fn history_candidates<'p>(plan:&'p Plan,check:bool)->Result<(crate::history_input::Input,Vec<OwnSlot<'p>>),String>{
    let mut a=crate::history_input::Input::new(&[plan.router.is_some() as u32,check as u32,
        visit_writes::first_sensitive_field(plan).is_some() as u32]);
    let mut rows=vec![];
    let mut types=BTreeMap::new();
    for (index,&id) in crate::resource::slots(plan).iter().enumerate(){
        if let Some((depth,routes))=slot_frame(plan,SlotsId(id)){
            let slot=plan.slot(SlotsId(id));
            let key=(routes,plan.str(slot.name),type_key(plan,slot.ty,0,&mut types)?);
            history_add_key(&mut a,&key);
            rows.push(OwnSlot{index,depth,key});
        }
    }
    Ok((a,rows))
}
fn history_scope(plan:&Plan,slots:&[OwnSlot<'_>])->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.routes.len() as u32,plan.query_params.len() as u32,
        super::expanded(plan) as u32,crate::route_scroll::private_paths(plan) as u32]);
    for row in &plan.routes{
        a.text(plan.str(row.name));a.text(plan.str(row.pattern));
        a.m.extend([row.parent.map_or(u32::MAX,|id|id.0),row.tab as u32,row.notfound as u32]);
    }
    for q in plan.query_params.iter(){a.text(plan.str(q.name));}
    for slot in slots{history_add_key(&mut a,&slot.key);}
    a
}
fn history_select(plan:&Plan,dev:bool,instances:bool,check:bool,n:usize)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[0,instances as u32,plan.facts.cold_region.is_some() as u32,
        dev as u32,super::enabled(plan) as u32,plan.router.is_some() as u32,check as u32,
        visit_writes::first_sensitive_field(plan).is_some() as u32,n as u32]);
    for &id in crate::resource::slots(plan).iter(){a.m.push(plan.slots[id as usize].owner.is_some() as u32);}
    a
}
fn history_depths(slots:&InstanceSlots<'_>,index:usize)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[1,index as u32]);
    for row in &slots.kept {a.m.extend([row.index as u32,row.depth as u32]);}
    a
}
fn history_session(plan:&Plan,source:&str,dev:bool,key:&str,own:bool)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[dev as u32,own as u32]);
    a.text(key);a.text(&crate::route_window::app_id_hash(plan,plan.facts.app_id.as_deref()));a.text(source);
    a
}
