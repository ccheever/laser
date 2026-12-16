// K lays out arms and selects the exact sequence of lowerer calls.
// Only the lowerer can supply these foreign Step programs.
struct Initializers {
    spans: Vec<u64>,
    order: Vec<u32>,
    bodies: Vec<(SlotsId, Body)>,
}

impl Initializers {
    fn compile(p:&Plan, lower: Lower) -> Result<(Self, bool),String> {
        use regions_k::ffi::{cr_schedule, CrArmedNode};
        let arm = |a:Option<exact_plan::ArmsId>| a.map_or(u32::MAX, |id| id.0);
        let owners:Vec<_> = p.slots.iter().map(|s| arm(s.owner)).collect();
        let nodes:Vec<_> = p.nodes.iter().map(|n| CrArmedNode {
            arm:arm(n.arm), handlers:n.handlers.len,
        }).collect();
        let mut spans = vec![0;p.arms.len()];
        let mut order = vec![0;owners.len()];
        let mut ids = vec![0;owners.len()];
        let reply = cr_schedule(&owners,&nodes,&mut spans,&mut ids,&mut order).unwrap();
        assert_ne!(reply,u64::MAX,"invalid initializer owner");
        let count = reply as u32 as usize;
        order.truncate(count);
        let mut bodies = Vec::with_capacity(count);
        for &id in &ids[..count] {
            let slot = SlotsId(id);
            bodies.push((slot,lower(p.code(p.slot(slot).init))?));
        }
        Ok((Self {spans, order, bodies}, reply>>32 != 0))
    }

    fn arm(&self, arm:usize) -> &[u32] {
        let span = self.spans[arm];
        &self.order[span as u32 as usize..(span>>32) as usize]
    }
}
