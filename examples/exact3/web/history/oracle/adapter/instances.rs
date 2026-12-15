
fn history_instance_input(plan:&Plan,authored:&Plan,dev:bool,slots:&InstanceSlots<'_>,local:bool,framed:bool)->crate::history_input::Input{
    let reached=crate::resource::slots(plan);
    let mut a=crate::history_input::Input::new(&[
        plan.facts.flat_view.get() as u32,plan.facts.cold_region.is_some() as u32,
        plan.router.is_some() as u32,dev as u32,enabled(plan) as u32,(!plan.mutations.is_empty()) as u32,
        wrap_direct_handlers(plan,dev) as u32,plan.facts.binding_graph.get() as u32,slots.keeps() as u32,
        slots.ordinary as u32,local as u32,framed as u32,reached.len() as u32,
        plan.slots.len() as u32,authored.handlers.len() as u32]);
    for &id in reached.iter(){
        let owner=plan.slots[id as usize].owner;
        let frame=owner.is_some_and(|o|plan.component_def_frames.iter().any(|f|plan.component_def(f.def).arm==o));
        a.m.extend([owner.map_or(0,|i|i.0+1),frame as u32]);
    }
    for s in &plan.slots{
        a.m.extend([s.owner.map_or(0,|i|i.0+1),crate::resource::sources::delayed(plan,s) as u32]);
    }
    for (i,h) in authored.handlers.iter().enumerate(){
        a.m.extend([(h.event==exact_plan::EventKind::Input) as u32,plan.facts.route_inputs.contains(&i) as u32]);
    }
    for node in plan.nodes.iter(){a.m.push(entry_frame(plan,&node) as u32);}
    a
}
