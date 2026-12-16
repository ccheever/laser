use crate::bindings_plan_view as shared;

// The shared code columns are immutable. The four writable buffers belong
// to one call, and a short buffer retries from the original inputs.
pub(super) fn member_policy(plan: &Plan, flags:u32, common:usize, arms:usize, all:&[Code]) -> u32 {
    let view = shared::code(plan);
    let owners = plan.slots.iter().map(|s|s.owner.is_some() as u8).collect::<Vec<_>>();
    let roots = all.iter().copied().map(shared::pack).collect::<Vec<_>>();
    let mut capacity = 64;
    loop {
        let n=crate::web_k::web_bindings_member_policy(flags,common.try_into().unwrap(),arms.try_into().unwrap(),
            &plan.code,&owners,&roots,&view.derives,&view.args,&view.pages,&view.resources,
            &mut vec![0;capacity],&mut vec![0;view.resources.len()/7],&mut vec![0;capacity],&mut vec![0;capacity]).unwrap();
        if n == -1 { capacity=crate::web_k::next_capacity(capacity).expect("binding output exceeds K slice length"); continue }
        return n.try_into().expect("invalid membership data")
    }
}

pub(super) struct MemberRoots {
    pub roots: Vec<u64>,
    pub handlers: Vec<u64>,
    pub actions: Vec<u64>,
    pub seeds: Vec<u32>,
}

pub(super) fn member_roots(plan:&Plan) -> MemberRoots {
    // Project the same visible rows as active::reached. Visibility and
    // drawing projections belong to their respective plan providers.
    let mut roots=plan.view_bindings().filter(|b| !crate::projection::props::inert_binding(b))
        .map(|b|shared::pack(b.expr)).collect::<Vec<_>>();
    roots.extend(plan.regions.iter().flat_map(|r| [shared::pack(r.subject),shared::pack(r.key)]));
    let mut handlers=vec![];
    let mut actions=vec![];
    for h in plan.view_handlers() {
        let body=shared::pack(plan.action(h.action).body);
        actions.push(body);
        handlers.extend([body,(u64::from(h.args.start)<<32)|u64::from(h.args.len)]);
    }
    for id in plan.facts.replies.actions() {
        let body=shared::pack(plan.action(id).body);
        actions.push(body);
        roots.push(body);
    }
    for u in &plan.component_uses {
        roots.extend(u.args.iter().map(|i|shared::pack(plan.arg(i).expr)));
    }
    for u in &plan.component_use_actions {
        let body=shared::pack(plan.action(u.target).body);
        actions.push(body);
        roots.push(body);
        roots.extend(u.curried.iter().map(|i|shared::pack(plan.arg(i).expr)));
    }
    for (_,node) in plan.view_nodes() {
        roots.extend(crate::drawing::codes(plan,&node).map(shared::pack));
    }
    roots.extend(plan.derives.iter().filter(|d|d.owner.is_none()).map(|d|shared::pack(d.body)));
    for t in plan.timers.iter() {
        let body=shared::pack(plan.action(t.action).body);
        roots.extend([shared::pack(t.gate),shared::pack(t.key),body]);
        actions.push(body)
    }
    roots.extend(plan.route_guards.iter().map(|g|shared::pack(g.predicate)));
    let mut seeds=plan.mutations.iter().map(|m|m.slot.0).collect::<Vec<_>>();
    seeds.extend(plan.component_def_frames.iter().flat_map(|f|f.slots.iter().map(|s|s.0)));
    MemberRoots {roots,handlers,actions,seeds}
}

pub(super) fn member_reached(plan:&Plan) -> Vec<u32> {
    let view=shared::code(plan);
    let MemberRoots{roots,handlers,actions,mut seeds}=member_roots(plan);
    let initial=seeds.len();
    seeds.resize(initial+view.init.len(),0);
    let mut capacity=64;
    loop {
        let mut dst=vec![0;capacity];
        let n=crate::web_k::web_bindings_reached(view.router,initial.try_into().unwrap(),&plan.code,&roots,&handlers,
            &actions,&view.derives,&view.args,&view.pages,&view.resources,&view.init,&mut seeds,
            &mut vec![0;capacity],&mut vec![0;view.resources.len()/7],&mut vec![0;capacity],&mut dst).unwrap();
        if n == -1 { capacity=crate::web_k::next_capacity(capacity).expect("binding output exceeds K slice length"); continue }
        dst.truncate(n.try_into().expect("invalid reachability data"));
        return dst.into_iter().map(|id|id.try_into().unwrap()).collect()
    }
}
