fn platform_flags(plan:&Plan)->Vec<u8> {
    plan.resources.iter().map(|r|platform(plan,r) as u8).collect()
}
fn shared_viewport(plan:&Plan)->bool {
    k::web_viewport_shared(&platform_flags(plan)).unwrap()
}
fn gated_viewport(plan:&Plan)->bool {
    let gates=plan.resources.iter().map(|r|(!r.gate.is_empty()) as u8).collect::<Vec<_>>();
    let ids=plan.mutation_refreshes.iter().map(|r|r.resource.0).collect::<Vec<_>>();
    let actions=plan.handlers.iter().map(|h|h.action)
        .chain(plan.timers.iter().map(|t|t.action))
        .chain(plan.mutations.iter().filter_map(|m|m.then));
    let mut ops=Vec::new();
    for action in actions {
        ops.extend(exact_plan::bytecode::instructions(plan.code(plan.action(action).body))
            .flatten().flat_map(|i|[i.op as u32,i.args[0] as u32]));
    }
    let sources=platform_flags(plan);
    k::web_viewport_gated(&sources,&gates,&ids).unwrap() || k::web_viewport_refresh(&sources,&ops).unwrap()
}
fn declaration_reads(plan:&Plan,row:&exact_plan::ResourcesRow)->Reads {
    let Some(field)=plan.type_(row.ty).fields.iter().next() else {return Reads::default()};
    let (names,mut sources):(Vec<_>,Vec<_>)=plan.resources.iter().map(|r|(r.name.0,r.source.0)).unzip();
    assert!(k::web_viewport_isolate(row.name.0,plan.field(field).name.0,&names,&platform_flags(plan),&mut sources).unwrap());
    let mut isolated=(**plan).clone();
    for (resource,source) in isolated.resources.iter_mut().zip(sources){
        resource.source=exact_plan::StrId(source);
    }
    Reads::of(&isolated)
}
