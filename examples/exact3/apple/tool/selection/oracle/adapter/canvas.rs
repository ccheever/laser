pub(crate) fn app_drawers_requested(plan: &exact_plan::Plan, app: &std::path::Path, compile_only: bool) -> bool {
    let v = super::at_views::project(plan);
    let mut path = vec![0; 16];
    let mut reply = 0;
    loop {
        let result = crate::at_bridge::at_selection_app_drawers_requested(
            &v.nodes, compile_only, reply, &mut path).expect("K drawer request");
        match result {
            0 => return false,
            1 => return true,
            size if size < 0 => path.resize((-size).try_into().unwrap(), 0),
            length => {
                let relative = std::str::from_utf8(&path[..length as usize]).unwrap();
                reply = if app.join(relative).is_file() { 1 } else { 2 };
            }
        }
    }
}

fn check_canvas_colour(plan: &exact_plan::Plan, node: exact_plan::NodesRow, site: usize, name: &str) -> crate::Result<()> {
    let v = super::at_views::project(plan);
    let mut row = [0; 33];
    row[13..17].copy_from_slice(&node.bindings.start.to_le_bytes());
    row[17..21].copy_from_slice(&node.bindings.len.to_le_bytes());
    let mut dst = Vec::new();
    loop {
        let result = crate::at_bridge::at_selection_check_canvas_colour(
            &row, &v.bindings, &v.derives, &plan.code, &v.spans, &v.text,
            site as u64, name.as_bytes(), &mut dst).expect("K Canvas colour");
        match result {
            0 => return Ok(()),
            size if size < 0 => dst.resize((-size).try_into().unwrap(), 0),
            length => {
                dst.truncate(length.try_into().unwrap());
                return Err(String::from_utf8(dst).unwrap().into());
            }
        }
    }
}
