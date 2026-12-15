fn bits(xs:&[bool])->u32 {xs.iter().rev().fold(0,|n,b|n*2+*b as u32)}
fn fact(op:u32,xs:&[bool])->bool { k::web_routing_facts(op,bits(xs)).unwrap()==1 }

pub(crate) fn input(plan:&Plan)->bool {
    fact(0,&[plan.router.is_some(),plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Navigate),
        plan.bindings.iter().any(|b|b.kind==exact_plan::BindingKind::Prop&&b.id==exact_kernel_style::PropId::Href as u16)])
}
pub(crate) fn expanded(plan:&Plan)->bool {
    fact(1,&[plan.slots.iter().any(|s|s.owner.is_some()),multiple_roots(plan),crate::route_scroll::back_or_select(plan)])
}
fn joined_fact(plan:&Plan)->bool {
    let single=|kind|plan.resources.iter().filter(|r|plan.type_(r.ty).kind==kind).count()==1;
    fact(2,&[expanded(plan),client(plan),plan.slots.len()>1,!plan.mutations.is_empty(),
        crate::route_scroll::back_or_select(plan),split::selected(plan),crate::route_window::enabled(plan),
        !plan.handlers.is_empty(),plan.resources.len()==2,plan.mutations.len()==1,
        single(exact_plan::TypeKind::List),single(exact_plan::TypeKind::Record)])
}
pub(crate) fn enabled(plan:&Plan)->bool {
    if plan.router.is_none(){return false}
    fact(3,&[true,plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Navigate),
        expanded(plan),client(plan),split::selected(plan),crate::route_window::enabled(plan),
        !plan.handlers.is_empty(),crate::admission::clock::enabled(plan),crate::window_mode::enabled(plan),
        plan.routes.iter().any(|r|plan.str(r.pattern).contains(':')&&!crate::static_pages::is_static_pages_route(plan,r)),
        !plan.query_params.is_empty(),crate::url_inputs::needed(plan),scalar_session(plan),crate::static_pages::is_scalar_session(plan)])
}
pub(crate) fn stateful(plan:&Plan)->bool {
    fact(4,&[!plan.resource_pages.is_empty(),input(plan),enabled(plan),crate::resource::sources::platforms(plan),
        scalar_session(plan),crate::static_pages::is_scalar_session(plan),crate::admission::clock::enabled(plan),
        joined(plan),crate::drawing::Drawings::any_surface(plan),crate::window_mode::enabled(plan),crate::app_data::esm::enabled(plan),
        plan.router.is_some(),expanded(plan),!plan.resources.is_empty(),!plan.mutations.is_empty(),!plan.query_params.is_empty(),
        !plan.handlers.is_empty(),plan.resources.iter().all(|r|matches!(plan.type_(r.ty).kind,exact_plan::TypeKind::Record|exact_plan::TypeKind::List))])
}
pub(crate) fn activated(plan:&Plan,development:bool)->bool{
    fact(5,&[plan.router.is_some(),development,enabled(plan),plan.facts.cold_region.is_some()])
}
pub(crate) fn repeat_page_gates(plan:&Plan)->bool{
    fact(6,&[!plan.resource_pages.is_empty(),crate::resource::sources::keyed(plan),crate::mutation::can_cycle_gates(plan)])
}
pub(crate) fn wrap_direct_handlers(plan:&Plan,development:bool)->bool{
    fact(7,&[plan.router.is_some(),development,crate::resource::transactional(plan),!plan.mutations.is_empty(),
        !plan.timers.is_empty(),crate::active::events::multiple(plan),crate::resource::guarded(plan,None)])
}
pub(crate) fn commit_blurs(plan:&Plan)->bool{
    fact(8,&[plan.router.is_some(),plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Blur)])
}
pub(crate) fn visit_state(_plan:&Plan)->bool{k::web_routing_visit().unwrap()!=0}
pub(crate) fn visit_runtime(_slots:&[usize],_index:usize,_state:bool,_s:&str)->String {
    k::write("visit",0,|_|k::web_routing_runtime()).unwrap()
}
pub(crate) fn varies(plan:&Plan,sample:&str)->bool {
    let mask=bits(&[stateful(plan),!plan.query_params.is_empty(),crate::url_inputs::needed(plan)]);
    k::web_routing_varies(mask,sample.as_bytes()).unwrap()==1
}
pub(crate) fn lowered_inputs(plan:&Plan,development:bool)->BTreeSet<usize>{
    let cold=plan.facts.cold_region.is_some();
    let flags=bits(&[development,expanded(plan),!plan.mutations.is_empty(),crate::control::admission::outside(plan),cold]);
    let events=plan.handlers.iter().map(|h|(h.event==exact_plan::EventKind::Input) as u8).collect::<Vec<_>>();
    let mut rows=Vec::new();
    for n in plan.nodes.iter() {
        rows.extend([n.handlers.start,n.handlers.len,
            (n.node_type==exact_kernel_style::NodeType::Control as u8) as u32,
            (!cold||crate::regions::included(plan,n.parent,n.arm)) as u32]);
    }
    let mut ids=vec![0;events.len()];
    let n=k::web_routing_inputs(flags,&events,&rows,&mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()].iter().map(|&i|i as usize).collect()
}

pub(crate) fn admit(plan:&Plan)->Result<(),Box<exact_diag::Diagnostic>>{
    let refresh=plan.handlers.iter().any(|h|exact_plan::bytecode::instructions(plan.code(plan.action(h.action).body))
        .any(|i| i.is_ok_and(|i|i.op==exact_plan::Opcode::Refresh)));
    let flags=bits(&[!plan.resource_pages.is_empty(),scalar_session(plan),refresh,stateful(plan),
        !plan.resources.is_empty(),!plan.mutations.is_empty(),!plan.handlers.is_empty(),plan.slots.len()!=1,
        plan.routes.iter().any(|r|!r.notfound&&r.parent.is_none())]);
    match k::web_routing_admit(flags).unwrap(){
        0=>Ok(()),
        1=>Err(refusal(STATIC,"Unsupported pair: resource refresh + scalar routes. Scalar routed refresh needs transactional action lowering",
            "Use a mutation refresh or add transactional scalar route actions").into()),
        2=>Err(refusal(STATIC,"Routed state needs visit-owned history and retirement lowering",
            "Add an action handler or mark the root route `tab` for multi-screen push stacks").into()),
        3=>Err(refusal(STATIC,"URL shells need a route root","Declare a literal tab root").into()),
        _=>unreachable!()
    }
}

pub(crate) fn commit_call(routed:bool,_visit:bool)->&'static str {
    static CALL:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if !routed {return ""}
    CALL.get_or_init(||k::write("commit",32,|dst|k::web_routing_commit(1,dst)).unwrap())
}
