// Borrow plan columns once per list cache fill. The shared facts module
// builds and queries the sorted index in K.
struct WindowIndex {
    rows: Vec<u32>,
    regions: Vec<u32>,
    arms: Vec<u32>,
}
impl WindowIndex {
    fn new(plan: &Plan) -> Self {
        let mut pairs = Vec::new();
        let mut regions = Vec::new();
        let mut components = Vec::new();
        let baked = plan.baked_arms();
        for n in plan.nodes.iter() {
            pairs.extend([
                n.parent.map_or(u32::MAX, |v| v.0),
                n.arm.map_or(u32::MAX, |v| v.0),
            ]);
        }
        for (i, r) in plan.regions.iter().enumerate() {
            let id = RegionsId(i as u32);
            let parent = r.parent.map_or(u32::MAX, |v| v.0);
            let arm = r.arm.map_or(u32::MAX, |v| v.0);
            pairs.extend([parent, arm]);
            components.push(plan.is_component_region(id) as u8);
            regions.extend([
                parent,
                arm,
                r.arms.iter().next().map_or(0, |v| v.0),
                r.arms.len as u32,
                baked.get(&id).map_or(u32::MAX, |&v| v as u32),
            ]);
        }
        let arms = plan.arms.iter().map(|a| a.region.0).collect();
        let mut rows = vec![0; pairs.len() * 2];
        let count = crate::windows_k::web_window_index(&pairs, &components, &mut rows).unwrap();
        rows.truncate(count.try_into().unwrap());
        Self {
            rows,
            regions,
            arms,
        }
    }
}
