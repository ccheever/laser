// Borrow the three immutable tables using the plan wire layout.
pub fn frame_bytes(plan: &exact_plan::Plan) -> (Vec<u8>, u64, u64) {
    let mut bytes = Vec::new();
    for row in &plan.component_def_frames {
        for word in [row.def.0, row.slots.start, row.slots.len,
                     row.action_props.start, row.action_props.len] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    let first = bytes.len() as u64;
    for row in &plan.component_use_frames {
        for word in [row.use_id.0, row.action_args.start, row.action_args.len,
                     row.slot_arm.map_or(u32::MAX, |arm| arm.0)] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    let second = bytes.len() as u64;
    for row in &plan.component_use_actions {
        for word in [row.target.0, row.curried.start, row.curried.len] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    (bytes, first, second)
}
