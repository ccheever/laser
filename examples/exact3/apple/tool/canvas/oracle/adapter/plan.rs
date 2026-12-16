pub fn check_plan(plan: &exact_plan::Plan) -> Result<(), String> {
    let mut rows = Vec::new();
    let mut names = Vec::new();
    for node in plan.nodes.iter() {
        rows.push(node.node_type);
        let (off, n) = if let Some(surface) = node.surface {
            let name = plan.str(plan.surface(surface).name);
            let off = u32::try_from(names.len()).unwrap();
            names.extend_from_slice(name.as_bytes());
            (off, u32::try_from(name.len()).unwrap())
        } else {
            (u32::MAX, 0)
        };
        rows.extend(off.to_le_bytes());
        rows.extend(n.to_le_bytes());
    }
    let mut dst = Vec::new();
    loop {
        let n = crate::ffi::at_recorded_canvas_check_plan(&rows, &names, &mut dst).unwrap();
        if n == 0 { return Ok(()); }
        if n > 0 { return Err(String::from_utf8(dst).unwrap()); }
        dst.resize((-n).try_into().unwrap(), 0);
    }
}
