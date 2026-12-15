// Read-only transport of Plan fields. The expression bytes stay opaque
// here. Parents, arm membership, child order and styles are resolved in K.
fn pack_plan(plan: &exact_plan::Plan) -> (Vec<u8>, Vec<u64>) {
    let mut src = vec![];
    let mut blob = |b: &[u8]| {
        let start = src.len() as u64;
        src.extend(b);
        start | ((b.len() as u64) << 32)
    };
    let mut p = vec![6; 6];
    for s in plan.strings.iter() {
        p.push(blob(s.as_bytes()));
    }
    p[1] = p.len() as u64;
    for slot in &plan.slots {
        p.push(blob(plan.str(slot.name).as_bytes()))
    }
    p[2] = p.len() as u64;
    for derive in &plan.derives {
        p.push(blob(plan.str(derive.name).as_bytes()))
    }
    p[3] = p.len() as u64;
    for def in &plan.component_defs {
        p.push(def.arm.0 as u64)
    }
    p[4] = p.len() as u64;
    p[5] = p[4] + 9 * (plan.nodes.len() + plan.component_uses.len()) as u64;
    let mut tail = vec![];
    for node in plan.nodes.iter() {
        let start = p[5] + tail.len() as u64;
        for bid in node.bindings.iter() {
            let b = plan.binding(bid);
            tail.extend([b.kind as u64, b.id as u64, blob(plan.code(b.expr))]);
        }
        let h = p[5] + tail.len() as u64;
        for hid in node.handlers.iter() {
            let handler = plan.handler(hid);
            tail.push(blob(plan.str(plan.action(handler.action).name).as_bytes()));
        }
        p.extend([
            node.parent.map_or(u64::MAX, |v| v.0 as u64),
            node.order as u64,
            node.arm.map_or(u64::MAX, |v| v.0 as u64),
            node.node_type as u64,
            start,
            node.bindings.len as u64,
            h,
            node.handlers.len as u64,
            u64::MAX,
        ]);
    }
    for cu in &plan.component_uses {
        p.extend([
            cu.parent.map_or(u64::MAX, |v| v.0 as u64),
            cu.order as u64,
            cu.arm.map_or(u64::MAX, |v| v.0 as u64),
            0,
            0,
            0,
            0,
            cu.args.len as u64,
            blob(plan.str(plan.component_def(cu.def).name).as_bytes()),
        ])
    }
    p.extend(tail);
    (src, p)
}
