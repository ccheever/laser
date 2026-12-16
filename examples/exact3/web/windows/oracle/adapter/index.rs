use crate::shared_plan_view::{view, baked, View};
fn route_inputs(plan:&Plan)->Vec<u32> {
    plan.facts.route_inputs.iter().map(|&id|id as u32).collect()
}
struct WindowIndex<'a> {
    view:&'a View,
    inputs:Vec<u32>,
    derives:Vec<u32>,
    bodies:Vec<u64>,
    ranges:Vec<u64>,
    ends:Vec<u32>,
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
        let code=crate::shared_plan_view::code(plan);
        let mut ranges=Vec::new();
        let mut ends=Vec::new();
        let mut scratch=vec![0;16];
        for row in code.resources.chunks_exact(7) {
            loop {
                let n=k::web_active_resource_inputs(row,&code.args,&code.pages,&mut scratch).unwrap();
                if n == -1 { grow_window_scratch(&mut scratch);continue; }
                ranges.extend_from_slice(&scratch[..usize::try_from(n).unwrap()]);
                ends.push(u32::try_from(ranges.len()).unwrap());
                break;
            }
        }
        Self{view:v,inputs:route_inputs(plan),derives,rows,regions,bodies:code.derives,ranges,ends}
    }
    fn scope(&self,plan:&Plan,code:exact_plan::Code,depth:u32)->u32{
        let mut stack=vec![0;16];
        let mut instructions=vec![0;96];
        loop {
            let mask=k::web_window_scope(&plan.code,crate::shared_plan_view::pack(code),depth,&self.bodies,
                &self.ranges,&self.ends,&mut stack,&mut instructions).unwrap();
            if mask != -1 {
                k::observed("scope");
                return mask.try_into().unwrap();
            }
            grow_window_scratch(&mut stack);
            grow_window_scratch(&mut instructions);
        }
    }
}
fn grow_window_scratch(rows: &mut Vec<u64>) {
    let next=rows.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(next>rows.len());
    rows.resize(next,0);
}
