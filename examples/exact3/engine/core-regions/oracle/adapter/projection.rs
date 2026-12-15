fn cr_tables(p: &exact_plan::Plan) -> [Vec<u32>; 6] {
    let arm = |a: Option<exact_plan::ArmsId>| a.map_or(u32::MAX, |a| a.0);
    [
        p.component_defs.iter().map(|d| d.arm.0).collect(),
        p.arms.iter().map(|a| arm(p.region(a.region).arm)).collect(),
        p.component_uses
            .iter()
            .flat_map(|u| [u.def.0, arm(u.arm)])
            .collect(),
        p.component_use_frames
            .iter()
            .flat_map(|f| [f.use_id.0, arm(f.slot_arm)])
            .collect(),
        p.component_def_frames.iter().map(|f| f.def.0).collect(),
        p.component_slots
            .iter()
            .flat_map(|s| [s.def.0, arm(s.arm)])
            .collect(),
    ]
}
