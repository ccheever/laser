// Shared node, region and arm tables are already borrowed for op 66.
// Append decoded opcodes and type ranges. K follows references and
// selects the router fields. An invalid program matters only if visited.
fn list_facts<'a>(
    plan: &'a Plan,
    nodes: &[u32],
    regions: &[u32],
    arms: &[u32],
) -> (Vec<u32>, Vec<&'a str>) {
    let mut a = vec![
        u32::MAX,
        u32::MAX,
        plan.router.map_or(u32::MAX, |r| r.0),
        plan.router.map_or(u32::MAX, |r| plan.slot(r).ty.0),
        NodeType::List as u32,
        exact_plan::RegionKind::Each as u32,
        Stdlib::Stack as u32,
        0,
        0,
        0,
        0,
        0,
    ];
    for (i, values) in [nodes, regions, arms].into_iter().enumerate() {
        a.extend_from_slice(values);
        a[7 + i] = a.len().try_into().unwrap();
    }
    for r in plan.regions.iter() {
        let mut row = [0u32; 8];
        if r.kind == exact_plan::RegionKind::Each {
            for item in exact_plan::bytecode::instructions(plan.code(r.subject)) {
                let Ok(op) = item else {
                    row[0] = u32::MAX;
                    break;
                };
                let at = 1 + 3 * row[0] as usize;
                if at < 8 {
                    row[at] = match op.op {
                        Opcode::LoadSlot => 1,
                        Opcode::LoadItem => 2,
                        Opcode::Field => 3,
                        Opcode::Call => 4,
                        Opcode::Return => 5,
                        _ => 0,
                    };
                    if at < 7 {
                        row[at + 1] = op.args[0] as u32;
                        row[at + 2] = (op.args[0] >> 32) as u32;
                    }
                }
                row[0] = row[0].saturating_add(1);
            }
        }
        a.extend(row);
    }
    a[10] = a.len().try_into().unwrap();
    for ty in plan.types.iter() {
        a.extend([
            ty.fields.start,
            ty.fields.len,
            ty.elem.map_or(u32::MAX, |t| t.0),
        ]);
    }
    a[11] = a.len().try_into().unwrap();
    let mut names = Vec::new();
    for f in plan.fields.iter() {
        a.push(f.ty.0);
        names.push(plan.str(f.name));
    }
    (a, names)
}
