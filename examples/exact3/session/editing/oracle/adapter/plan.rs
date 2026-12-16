fn edit_derives(plan: &exact_plan::Plan) -> Vec<u32> {
    plan.derives
        .iter()
        .flat_map(|r| {
            [
                r.body.offset,
                r.body.len,
                r.owner.map_or(u32::MAX, |x| x.0),
                u32::from(r.unsettled),
                r.ty.0,
            ]
        })
        .collect()
}

fn edit_nodes(compiled: &Compiled<'_>, path: &Path, head: Span) -> Vec<usize> {
    use std::os::unix::ffi::OsStrExt;
    let mut rows = Vec::new();
    let mut text = Vec::new();
    let mut nodes = vec![0; compiled.plan.nodes.len()];
    for i in 0..nodes.len() {
        if let Some((file, (at, _))) = compiled.map.node(i) {
            let bytes = file.as_os_str().as_bytes();
            rows.extend([
                u32::try_from(text.len()).unwrap(),
                u32::try_from(bytes.len()).unwrap(),
                at.line,
                at.col,
            ]);
            text.extend(bytes);
        } else {
            rows.extend([u32::MAX, 0, 0, 0]);
        }
    }
    let count = k::ses_edit_nodes(
        &rows,
        &text,
        path.as_os_str().as_bytes(),
        head.line,
        head.col,
        &mut nodes,
    )
    .unwrap();
    nodes.truncate(count.try_into().unwrap());
    nodes.into_iter().map(|n| n as usize).collect()
}
