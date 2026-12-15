#[cfg(test)]
pub(super) fn sample_instances() {
    use crate::history_input::Input;
    sample_edits();
    for (s,from,to) in [
        ("",""," "),
        ("'x'",""," "),
        ("'unterminated","",""),
        ("slotX + slot0 + slo","slot0","hit"),
        ("slotX","slot0","wrong"),
        ("x + slot0","slot0","atEnd"),
        ("s0+s00+as0+s0$+s0+λs0+s0β","s0","x"),
        ("'s0' + \"x\\\"s0\" + `\\`s0` + s0","s0","🕊"),
        ("s0 + 's0","s0",""),
        ("write(7,a) + write(7,b)","write(7,","routeWrite(7,k,"),
        ("aα + α + α2 + α","α","x"),
    ] {
        let mut input=Input::default();
        for item in [s,from,to] {input.text(item);}
        input.record("route_instances", code_replace(s,from,to).as_bytes());
    }
}
#[cfg(test)]
pub(super) fn sample_depths(plan:&Plan) {
    use crate::history_input::Input;
    let slots=InstanceSlots::select(plan,true,true).unwrap();
    // DEPTH
    let route_enabled=enabled(plan);
    // LOCALS
    sample_plan(plan,&slots,locals,framed_slots);
    let mut expected=vec![framed_slots as u8,locals as u8];
    expected.extend(json!(depths).to_string().bytes());
    Input::depths(plan,&slots,route_enabled).record("instance_depths",&expected);
}

#[cfg(test)]
fn sample_plan(plan:&Plan, slots:&InstanceSlots<'_>, locals:bool, framed:bool){
    // Observe the branch conditions and hook order of the original lowering.
    for dev in [true,false]{
        let mut tasks=vec![];
        let mut push=|op:u8,index:usize|{tasks.push(op);tasks.extend((index as u32).to_le_bytes());};
        let reached=crate::resource::slots(plan);
        if !plan.facts.flat_view.get(){
            for (i,&id) in reached.iter().enumerate(){
                let Some(owner)=plan.slots[id as usize].owner else{continue};
                if plan.component_def_frames.iter().any(|df|plan.component_def(df.def).arm==owner){continue}
                if !plan.slots.iter().any(|s|s.owner==Some(owner)&&crate::resource::sources::delayed(plan,s)){push(1,i);}
            }
            if wrap_direct_handlers(plan,dev){push(2,0)}
            if !dev && plan.mutations.is_empty(){
                for (i,h) in plan.handlers.iter().enumerate(){
                    if h.event==exact_plan::EventKind::Input && plan.facts.route_inputs.contains(&i){push(3,i)}
                }
            }
            for (i,&id) in reached.iter().enumerate().rev(){
                if plan.slots[id as usize].owner.is_some(){push(4,i);push(16,i)}
            }
        }
        if plan.facts.cold_region.is_some(){push(5,0)}
        else{
            if plan.router.is_some() && !plan.facts.flat_view.get(){
                for (id,n) in plan.nodes.iter().enumerate(){if entry_frame(plan,&n){push(6,id)}}
            }
            let delayed=plan.slots.iter().any(|s|s.owner.is_some()&&crate::resource::sources::delayed(plan,s));
            push(7,delayed as usize);
            if plan.facts.binding_graph.get(){push(8,0)}
            if framed{push(9,0)}
            if delayed{
                if slots.keeps(){push(9,1)}
                push(9,2);push(9,3);
            }
            if locals{push(10,0)}
            push(11,(!slots.keeps()||slots.ordinary) as usize);
            push(12,locals as usize);
            push(13,(plan.router.is_some()&&(dev||enabled(plan))) as usize);
            if plan.facts.binding_graph.get(){push(14,0)}
            push(15,plan.facts.binding_graph.get() as usize);
        }
        history_instance_input(plan,plan,dev,slots,locals,framed).record("instance_plan",&tasks);
    }
}
#[cfg(test)]
fn sample_edits(){
    use crate::history_input::Input;
    let record=|op:u32,i:u32,s:&str,answer:String|{
        Input{m:vec![op,i],data:s.as_bytes().to_vec()}.record("instance_edit",answer.as_bytes());
    };
    for i in [0,1,128,u32::MAX]{
        let body="func('λ')";
        record(1,i,body,format!("(routeLocal({i},k),{body})"));
        record(4,i,"",format!("s{i}\0routeLocal({i},k).value"));
        record(16,i,"",format!("write({i},\0routeWrite({i},k,"));
    }
    let view="e=>{e.stopPropagation();λ;gates();render()}";
    record(2,0,view,view.replace("e=>{e.stopPropagation();","e=>{e.stopPropagation();turn(()=>{").replace("gates();render()}","})}"));
    // HOOKS
    let depths=vec![-1,0,1,20];
    record(10,0,&json!(depths).to_string(),format!("const routeDepth={};",json!(depths)));
    record(11,0,"","ordinary-local".into());record(12,0,"","route-locals".into());
    for routed in [false,true]{
        let call=commit_call(routed,false);
        record(13,routed as u32,call,format!("patch(r,prepared);{call}"));
        let scope=if routed{"scopeNew()"}else{"new Set()"};
        record(15,routed as u32,view,format!("{{routeSeen={scope};return {view}}}"));
    }
}
