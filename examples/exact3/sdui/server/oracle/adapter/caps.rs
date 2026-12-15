fn pack_capabilities(plan: &exact_plan::Plan) -> (Vec<u8>, Vec<u64>) {
    let mut s = vec![];
    let mut span = |name: &str| {
        let start = s.len() as u64;
        s.extend(name.as_bytes());
        start | ((name.len() as u64) << 32)
    };
    let mut p = vec![5; 5];
    for row in plan.nodes.iter() {
        p.push(row.node_type as u64)
    }
    p[1] = p.len() as u64;
    for row in plan.theme.iter() {
        p.push(span(plan.str(row.name)))
    }
    p[2] = p.len() as u64;
    for row in plan.types.iter() {
        p.extend([
            row.kind as u64,
            row.elem.map_or(u64::MAX, |e| e.0 as u64),
            span(plan.str(row.name)),
        ])
    }
    p[3] = p.len() as u64;
    for def in plan.component_defs.iter() {
        p.extend([span(plan.str(def.name)), def.props.len as u64]);
        for id in def.props.iter() {
            let prop = plan.derive(id);
            p.extend([span(plan.str(prop.name)), prop.ty.0 as u64])
        }
    }
    p[4] = p.len() as u64;
    for action in plan.actions.iter() {
        p.extend([span(plan.str(action.name)), action.params.len as u64]);
        for id in action.params.iter() {
            let param = plan.param(id);
            p.extend([span(plan.str(param.name)), param.ty.0 as u64])
        }
    }
    (s, p)
}
