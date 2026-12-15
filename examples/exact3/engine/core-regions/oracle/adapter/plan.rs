fn cr_places(p: &exact_plan::Plan) -> [Vec<u32>; 5] {
    let node = |n: Option<exact_plan::NodesId>| n.map_or(u32::MAX, |n| n.0);
    let arm = |a: Option<exact_plan::ArmsId>| a.map_or(u32::MAX, |a| a.0);
    [
        p.nodes
            .iter()
            .flat_map(|n| [node(n.parent), n.order])
            .collect(),
        p.arms.iter().map(|a| a.region.0).collect(),
        p.component_defs
            .iter()
            .map(|d| d.arm.0)
            .chain(p.component_use_frames.iter().map(|f| arm(f.slot_arm)))
            .collect(),
        p.regions
            .iter()
            .flat_map(|r| [node(r.parent), arm(r.arm), r.order])
            .collect(),
        p.component_uses
            .iter()
            .flat_map(|u| [node(u.parent), arm(u.arm), u.order, u.def.0])
            .collect(),
    ]
}
