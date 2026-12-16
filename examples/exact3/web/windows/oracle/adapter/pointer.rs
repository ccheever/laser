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
    let cards=Cards::new(&plan);
    let mut sites=vec![0;plan.nodes.len()*2];
    for (i,node) in plan.nodes.iter().enumerate(){
        if cards.card(i).is_some(){
            sites[2*i]=cards.sites[i].guard;
            sites[2*i+1]=u32::from(!visibility(&plan,&node).1);
        }
    }
    PointerChecks{sites,guards:cards.guards}
}
