fn register_plan_stacks<B: AndroidShaperBridge>(
    shaper: &mut AndroidShaper<B>,
    plan: &exact_plan::Plan,
) {
    use exact_plan::StackMemberKind as K;
    for (idx, stack) in plan.stacks.iter().enumerate() {
        let mut members = Vec::new();
        for m_id in stack.members.iter() {
            let m = plan.stack_member(m_id);
            let name = m.family.map_or("", |fid| plan.str(plan.familie(fid).name));
            let kind = match m.kind {
                K::Family => 0,
                K::UiSerif => 1,
                K::Serif => 2,
                K::UiMonospace => 3,
                K::Monospace => 4,
                _ => 5,
            };
            let mut dst = vec![0; 11 + name.len()];
            let size =
                crate::ah_k::ah_tier2_member(idx as u32, kind, name.as_bytes(), &mut dst).unwrap();
            if size != 0 {
                dst.truncate(usize::try_from(size).unwrap());
                members.push(String::from_utf8(dst).unwrap());
            }
        }
        if crate::ah_k::ah_tier_register(members.len() as u32).unwrap() {
            shaper.fonts.register_custom_stack(idx as u16, members);
        }
    }
}
