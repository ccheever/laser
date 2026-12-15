// Transport both parent and arm, even on rows with both set.
fn rows(plan: &exact_plan::Plan) -> Vec<u32> {
    let mut rows = Vec::new();
    macro_rules! add {
        ($tag:expr, $id:expr, $row:expr, $flags:expr) => {
            rows.extend([
                $tag,
                $id as u32,
                $row.parent.map_or(0, |id| id.0 + 1),
                $row.arm.map_or(0, |id| id.0 + 1),
                $row.order,
                $flags,
            ])
        };
    }
    for (i, n) in plan.nodes.iter().enumerate() {
        add!(0, i, n, 0);
    }
    for (i, r) in plan.regions.iter().enumerate() {
        add!(
            1,
            i,
            r,
            plan.is_component_region(exact_plan::RegionsId(i as u32)) as u32
                | ((r.kind == exact_plan::RegionKind::Each) as u32) << 1
        );
    }
    for (i, u) in plan.component_uses.iter().enumerate() {
        add!(2, i, u, 0);
    }
    for (i, s) in plan.component_slots.iter().enumerate() {
        add!(3, i, s, 0);
    }
    for (i, s) in plan.slots.iter().enumerate() {
        rows.extend([
            4,
            i as u32,
            0,
            s.owner.map_or(0, |id| id.0 + 1),
            0,
            (s.init.len != 0) as u32,
        ]);
    }
    rows
}
