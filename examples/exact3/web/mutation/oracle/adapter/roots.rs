// The region owner supplies settled ordinals (including sparse guards).
// Columns outside the shared view retain their original action and arg ids.
fn mutation_walk(plan:&Plan,root:Option<exact_plan::Code>,query:u32,router:u32)->bool {
    let view=mutation_view::view(plan);
    let code=mutation_view::code(plan);
    let none=mutation_view::NONE;
    let routed=plan.facts.route_arms.is_some();
    let roots:Vec<_>=root.into_iter().map(|c|k::WebMutationCode{
        kind:0,id:0,offset:c.offset,length:c.len}).collect();
    let baked=mutation_view::baked(plan.regions.len(),
        plan.baked_arms().iter().map(|(id,n)|(id.0 as usize,*n)));
    let route:Vec<_>=(0..plan.regions.len()).map(|i|
        plan.route_arm(i as u32).map_or(none,|n|n.try_into().unwrap())).collect();
    let inputs:Vec<_>=plan.facts.route_inputs.iter().map(|&i|i.try_into().unwrap()).collect();
    let mut extra=Vec::new();
    for m in &plan.mutations {
        extra.extend([0,0,0,0,0,m.then.map_or(none,|a|a.0)]);
    }
    for t in plan.timers.iter() {
        extra.extend([1,t.gate.offset,t.gate.len,t.key.offset,t.key.len,t.action.0]);
    }
    for u in plan.component_uses.iter() {
        let parent=u.parent.map_or(none,|p|p.0);
        let arm=u.arm.map_or(none,|a|a.0);
        extra.extend([2,parent,arm,u.args.start,u.args.len,none]);
    }
    for frame in plan.component_use_frames.iter() {
        extra.extend([5,frame.use_id.0,frame.action_args.start,frame.action_args.len,0,0]);
    }
    for a in plan.component_use_actions.iter() {
        extra.extend([6,0,0,a.curried.start,a.curried.len,a.target.0]);
    }
    let owners:Vec<_>=plan.derives.iter().map(|d|d.owner.is_some() as u8).collect();
    let mut scratch=vec![0;code.args.len()*3+2];
    let value=k::web_mutation_view_walk(&plan.code,&roots,query,routed as u8,router,
        &view.nodes,&view.regions,&view.arms,&view.bindings,&view.handlers,&view.actions,
        &baked,&route,&inputs,plan.facts.cold_region.is_some() as u8,
        exact_plan::EventKind::Navigate as u32,&extra,&code.derives,&owners,&code.init,
        &code.resources,&code.args,&code.pages,&mut scratch).unwrap();
    k::checked(value).expect("validated code descriptors")==1
}
