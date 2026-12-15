    use crate::windows_k as k;
    let pages=crate::derive::page_view(plan,region.subject).is_some();
    let own=pages&&exact_core_regions::template::delivered::own(plan.code(region.key));
    let captures=[Opcode::LoadSlot,Opcode::LoadResource,Opcode::LoadDerive,Opcode::LoadBound]
        .into_iter().any(|op|!crate::active::access(plan,region.key,op).is_empty());
    let parent=Some(NodesId(root as u32));
    let regions=plan.regions.iter().any(|r|r.parent==parent&&r.arm==row.arm);
    let flags=k::flags(&[pages,own,captures,regions,fragments,patch_items]);
    let parents=plan.arms.iter().map(|a|plan.region(a.region).arm.map_or(0,|i|i.0+1)).collect::<Vec<_>>();
    let owners=plan.slots.iter().map(|s|s.owner.map_or(0,|i|i.0+1)).collect::<Vec<_>>();
    let nodes=std::cell::RefCell::new(Vec::new());
    let add=|n:&NodesRow,_:u32|{
        let special=k::flags(&[n.handlers.len>1,n.handlers.iter().any(|h|plan.handler(h).event!=EventKind::Press),
            crate::active::events::form(plan,n),plan.facts.drawings.admits(plan,n),plan.facts.worlds.admits(plan,n),
            n.bindings.iter().any(|id|{let b=plan.binding(id);b.kind==BindingKind::Prop&&b.id==PropId::Autofocus as u16}),
            n.bindings.iter().any(|id|{let b=plan.binding(id);b.kind==BindingKind::Prop&&b.id==PropId::Mode as u16})]);
        nodes.borrow_mut().push(n.node_type as u32|(special<<8));
        false
    };
    add(row,0);
    descendants(plan,parent,row.arm,0,&add);
    let mask=k::web_window_classify(arm.0+1,&parents,&owners,&nodes.into_inner(),flags).unwrap();
    assert!(mask>=0);
    k::observed("classify");
    (mask&1!=0,mask&2!=0,mask&4!=0)
}
pub(super) fn lazy_parent(plan:&Plan,parent:Option<NodesId>,outlet:bool)->Option<Window>{
    let p=parent?;
    let w=super::pitch(plan,p)?;
    crate::windows_k::web_window_lazy_parent(true,outlet,crate::resource::navigation_shell(plan,p),w.lazy).unwrap().then_some(w)
}
