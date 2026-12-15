#[cfg(test)]
pub(super) fn sample_kept(plan:&Plan) {
    use crate::history_input::Input;
    for i in 0..plan.arms.len().min(6){
        let arm=ArmsId(i as u32);
        let paths=frame_paths(plan,arm);
        let mut bytes=vec![];
        for path in &paths{
            bytes.extend((path.len() as u32).to_le_bytes());
            for id in path{bytes.extend(id.0.to_le_bytes());}
        }
        history_paths(plan,arm).record("kept_paths",&bytes);
        for path in paths {
            let mut answer=vec![0];
            if let Some((depth,routes))=path_frame(plan,&path){
                answer[0]=depth as u8;
                for r in routes{
                    answer.extend((plan.routes.iter().position(|row|plan.str(row.name)==r).unwrap() as u32).to_le_bytes());
                }
            }
            history_frame(plan,&[path]).record("kept_frame",&answer);
        }
    }
    for (i,slot) in plan.slots.iter().enumerate(){
        if let Some(arm)=slot.owner{
            let mut bytes=vec![0];
            if let Some((depth,routes))=slot_frame(plan,SlotsId(i as u32)){
                bytes[0]=depth as u8;
                for r in routes{bytes.extend((plan.routes.iter().position(|row|plan.str(row.name)==r).unwrap() as u32).to_le_bytes());}
            }
            history_frame(plan,&frame_paths(plan,arm)).record("kept_frame",&bytes);
        }
    }
    if let Some(slot)=plan.slots.iter().next(){
        for (depth,cached) in [(0,false),(64,false),(65,false),(65,true)]{
            let mut seen=BTreeMap::new();
            if cached {type_key(plan,slot.ty,0,&mut seen).unwrap();}
            let input=history_type(plan,slot.ty,depth,&seen);
            let mut bytes=vec![0];
            match type_key(plan,slot.ty,depth,&mut seen){
                Ok(d)=>{bytes.extend(d);for (id,key) in seen{bytes.extend(id.to_le_bytes());bytes.extend(key);}},
                Err(e)=>{bytes[0]=1;bytes.extend(e.bytes());}
            }
            input.record("kept_type",&bytes);
        }
    }
    for &(dev,delayed,startup) in &[(false,true,true),(true,false,false)] {
        let reached=crate::resource::slots(plan);
        let mut choices=vec![InstanceSlots::select(plan,dev,true).unwrap()];
        if !reached.is_empty() {
            choices.push(InstanceSlots{ordinary:true,kept:vec![OwnSlot{index:0,depth:1,key:(vec![],"test",[0;32])}]});
        }
        for slots in choices {
        let mut args=Input::new(&[dev as u32,delayed as u32,startup as u32,slots.ordinary as u32,plan.facts.binding_graph.get() as u32]);
        let reached=crate::resource::slots(plan);
        for (pos,slot) in slots.kept.iter().enumerate() {
            args.m.push(slot.index as u32);
            let ty=plan.slot(SlotsId(reached[slot.index])).ty;
            let check=if crate::list_maximum::contains(plan,ty){crate::list_maximum::admit(plan,ty,format!("row[{pos}]"),"kept value")}else{String::new()};
            args.text(&check);
        }
        args.record("route_kept_emit",instances(plan,dev,delayed,startup,&slots).as_bytes());
        }

        for (key,tail) in [("",""),("","a"),("abc","xabc;"),("abc",""),("abc","abcabc"),("λ\"\n",""),("patch(r,prepared);","patch(r,prepared);settled()")]{
            let mut input=Input::new(&[dev as u32,key.len() as u32]);
            input.data.extend(key.bytes());input.data.extend(tail.bytes());
            let answer=wire(tail.into(),key,dev);
            let mut bytes=vec![answer.is_err() as u8];
            bytes.extend(answer.unwrap_or_else(|e|e).bytes());
            input.record("kept_wire",&bytes);
        }
        let slots=eligible(plan,true).unwrap();
        let (key,own)=scope_key(plan).unwrap();
        let mut bytes=vec![own as u8];
        bytes.extend(key.bytes());
        history_scope(plan,&slots).record("kept_scope",&bytes);
        let source="/*kept-prune{*/a/*}else{*/b/*}kept-prune*//*owner-kept{*/y/*}else{*/n/*}owner-kept*//*app.key*//*kept-work{*/x/*}else{*/z/*}kept-work*/";
        history_session(plan,source,dev,&key,own).record("kept_session",session(plan,source,dev).unwrap().as_bytes());
        let (input,candidates)=history_candidates(plan,true).unwrap();
        let mut bytes=vec![];
        for slot in &slots{
            let id=candidates.iter().position(|r|r.index==slot.index).unwrap();
            bytes.extend((id as u32).to_le_bytes());bytes.extend((slot.key.1.len() as u32).to_le_bytes());
        }
        input.record("kept_keys",&bytes);
        for instances in [true,false]{
            let s=InstanceSlots::select(plan,dev,instances).unwrap();
            let want=instances && plan.facts.cold_region.is_none() && (dev||super::enabled(plan));
            let request=plan.router.is_some() && visit_writes::first_sensitive_field(plan).is_none();
            history_select(plan,dev,instances,true,s.kept.len()).record("kept_select",&[want as u8,s.ordinary as u8,request as u8]);
            for id in 0..=s.kept.len(){
                history_depths(&s,id).record("kept_select",&[s.keeps() as u8,s.kept_depth(id).unwrap_or(0) as u8]);
            }
        }
        // NOTE
        Input::new(&[1,1,1,dev as u32,1]).record("kept_note",message.as_bytes());
        Input::new(&[1,1,0,dev as u32,1]).record("kept_note",&[]);
    }
}
