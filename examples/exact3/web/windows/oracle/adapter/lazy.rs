pub(super) fn classify(plan:&Plan, arm:exact_plan::ArmsId, root:u32, region:&exact_plan::RegionsRow,
        index:&super::WindowIndex, walk:&[u32], mask:u32) -> u32 {
    use crate::windows_k as k;
    let pages=crate::derive::page_view(plan,region.subject).is_some();
    let access=[Opcode::LoadSlot,Opcode::LoadResource,Opcode::LoadDerive,Opcode::LoadBound]
        .map(|op|crate::active::access(plan,region.key,op).len() as u32);
    let owners=plan.slots.iter().map(|s|s.owner.map_or(0,|i|i.0+1)).collect::<Vec<_>>();
    let v=index.view;
    let facts=std::iter::once(root).chain(walk.chunks_exact(2).map(|v|v[0])).map(|site|{
        let n=plan.node(NodesId(site));
        k::flags(&[crate::active::events::form(plan,&n),plan.facts.drawings.admits(plan,&n),plan.facts.worlds.admits(plan,&n)])
    }).collect::<Vec<_>>();
    let result=k::web_window_view_lazy(&v.nodes,&v.regions,&v.arms,&v.bindings,&v.handlers,&index.inputs,
        &index.regions,walk,&facts,&owners,&access,arm.0,root,mask,pages,plan.code(region.key),
        &mut vec![0;v.arms.len()],&mut vec![0;facts.len()]).unwrap();
    k::observed("classify");
    result.try_into().unwrap()
}
pub(super) fn lazy_parent(plan:&Plan,parent:Option<NodesId>,outlet:bool)->Option<Window>{
    let p=parent?;
    let w=super::pitch(plan,p)?;
    crate::windows_k::web_window_lazy_parent(true,outlet,crate::resource::navigation_shell(plan,p),w.lazy).unwrap().then_some(w)
}
