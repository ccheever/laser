#[cfg(test)]
pub(super) fn sample_kept(plan:&Plan) {
    use crate::history_input::Input;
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
        let mut input=Input::new(&[dev as u32,3]);
        input.data=b"abcxabc;".to_vec();
        input.record("kept_wire",wire("xabc;".into(),"abc",dev).unwrap().as_bytes());
    }
}
