use crate::shared_plan_view::{view, baked, View};
fn route_inputs(plan:&Plan)->Vec<u32> {
    plan.facts.route_inputs.iter().map(|&id|id as u32).collect()
}
struct WindowIndex<'a> {
    view:&'a View,
    inputs:Vec<u32>,
    derives:Vec<u32>,
    rows:Vec<u32>,
    regions:Vec<u32>,
}
impl<'a> WindowIndex<'a> {
    fn new(plan:&Plan,v:&'a View)->Self {
        let baked=baked(plan.regions.len(),plan.baked_arms().iter().map(|(id,&arm)|(id.0 as usize,arm as usize)));
        let components:Vec<_>=(0..plan.regions.len()).map(|i|plan.is_component_region(RegionsId(i as u32)) as u8).collect();
        let mut pairs=vec![0;2*(plan.nodes.len()+plan.regions.len())];
        let mut rows=vec![0;pairs.len()*2];
        let mut regions=vec![0;5*plan.regions.len()];
        let count=k::web_window_view_index(&v.nodes,&v.regions,&baked,&components,&mut pairs,&mut regions,&mut rows).unwrap();
        rows.truncate(count.try_into().unwrap());
        let derives=plan.derives.iter().flat_map(|d|[
            d.body.offset,d.body.len,d.owner.map_or(u32::MAX,|id|id.0),d.unsettled as u32,d.ty.0
        ]).collect();
        Self{view:v,inputs:route_inputs(plan),derives,rows,regions}
    }
}
