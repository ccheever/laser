fn ordered_sites(plan:&Plan,ids:impl Iterator<Item=NodesId>)->Vec<NodesId>{
    let sites:Vec<_>=ids.map(|id|id.0).collect();
    let mut out=vec![0;plan.nodes.len()];
    let count=crate::windows_k::web_grouped_sites(&sites,&mut out).unwrap();
    out[..usize::try_from(count).unwrap()].iter().copied().map(NodesId).collect()
}
fn code_word(c:Code)->u64 { ((c.offset as u64)<<32)|c.len as u64 }

#[derive(Default)]
pub(crate) struct PointerChecks {
    sites: Vec<u32>,
    guards: Vec<crate::windows_k::WebWindowsGuard>,
}
pub(crate) fn pointer_checks(plan:&exact_plan::Plan)->PointerChecks{
    if !selected(plan)||!crate::viewport_pointer::declared(plan){return PointerChecks::default()}
    let plan=Plan::new(plan);
    let cards=cards(&plan);
    let guards=plan.arms.iter().map(|a|{
        let r=plan.region(a.region);
        crate::windows_k::WebWindowsGuard{
            region:if r.kind==RegionKind::When{a.region.0+1}else{0},
            outer:r.arm.filter(|_|r.parent.is_none()).map_or(0,|id|id.0+1),
            subject:code_word(r.subject),
        }
    }).collect();
    let mut sites=vec![0;plan.nodes.len()*2];
    for (i,node) in plan.nodes.iter().enumerate(){
        if parent(&plan,node.parent,node.arm).is_some_and(|p|cards.contains(&p)){
            sites[2*i]=node.arm.filter(|_|node.parent.is_none()).map_or(0,|a|a.0+1);
            sites[2*i+1]=u32::from(!visibility(&plan,&node).1);
        }
    }
    PointerChecks{sites,guards}
}
