fn platform_flags(plan:&Plan)->Vec<u8> {
    plan.resources.iter().map(|r|platform(plan,r) as u8).collect()
}
fn shared_viewport(plan:&Plan)->bool {
    k::web_viewport_shared(&platform_flags(plan)).unwrap()
}
fn gated_viewport(plan:&Plan)->bool {
    let v=crate::vp::plan_view::view(plan);
    let c=crate::vp::plan_view::code(plan);
    let ids=plan.mutation_refreshes.iter().map(|r|r.resource.0).collect::<Vec<_>>();
    let timers=plan.timers.iter().map(|t|t.action.0).collect::<Vec<_>>();
    let mutations=plan.mutations.iter().map(|m|m.then.map_or(crate::vp::plan_view::NONE,|id|id.0)).collect::<Vec<_>>();
    let result=k::web_viewport_gated_view(&plan.code,&platform_flags(plan),&c.resources,
        &v.handlers,&v.actions,&timers,&mutations,&ids).unwrap();
    assert!(result>=0);
    // CHECK_GATES
    result!=0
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
