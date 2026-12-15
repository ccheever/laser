pub(super) fn classify(plan:&Plan, arm:exact_plan::ArmsId, root:u32, region:&exact_plan::RegionsRow,
        regions:&[u32], walk:&[u32], mask:u32) -> u32 {
    use crate::windows_k as k;
    let pages=crate::derive::page_view(plan,region.subject).is_some();
    let access=[Opcode::LoadSlot,Opcode::LoadResource,Opcode::LoadDerive,Opcode::LoadBound]
        .map(|op|crate::active::access(plan,region.key,op).len() as u32);
    let parents=plan.arms.iter().map(|a|plan.region(a.region).arm.map_or(0,|i|i.0+1)).collect::<Vec<_>>();
    let owners=plan.slots.iter().map(|s|s.owner.map_or(0,|i|i.0+1)).collect::<Vec<_>>();
    let mut nodes=Vec::new();
    let mut events=Vec::new();
    let mut bindings=Vec::new();
    for id in std::iter::once(root).chain(walk.chunks_exact(2).map(|v|v[0])) {
        let n=plan.node(NodesId(id));
        events.clear();
        events.extend(n.handlers.iter().map(|h|plan.handler(h).event as u32));
        bindings.clear();
        bindings.extend(n.bindings.iter().map(|id|{
            let b=plan.binding(id);
            ((b.kind as u32)<<16)|b.id as u32
        }));
        let facts=k::flags(&[crate::active::events::form(plan,&n),plan.facts.drawings.admits(plan,&n),plan.facts.worlds.admits(plan,&n)]);
        nodes.push(k::web_window_lazy_node(n.node_type as u32,facts,&events,&bindings).unwrap());
    }
    let owner=plan.node(NodesId(root)).arm.map_or(u32::MAX,|id|id.0);
    let result=k::web_window_lazy_policy(arm.0+1,root,owner,regions,&parents,&owners,&nodes,pages,
        plan.code(region.key),&access,mask).unwrap();
    k::observed("classify");
    result.try_into().unwrap()
}
pub(super) fn lazy_parent(plan:&Plan,parent:Option<NodesId>,outlet:bool)->Option<Window>{
    let p=parent?;
    let w=super::pitch(plan,p)?;
    crate::windows_k::web_window_lazy_parent(true,outlet,crate::resource::navigation_shell(plan,p),w.lazy).unwrap().then_some(w)
}
