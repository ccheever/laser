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

pub(crate) fn drawing_worker(app: &std::path::Path, target: Option<&std::path::Path>) -> crate::Result<std::path::PathBuf> {
    let mut state = [0; 2];
    let mut request = Vec::new();
    let mut event = 0;
    let mut hourly = None;
    let mut built = None;
    loop {
        let op = crate::at_bridge::at_selection_drawing_worker(target.is_some(), event,
            &mut state, &mut request).expect("K drawing worker");
        match op {
            1 => {
                crate::raise_open_file_limit();
                event = 1;
            }
            2 => {
                let key = std::str::from_utf8(&request[..state[1] as usize]).unwrap();
                hourly = std::env::var_os(key);
                event = if hourly.is_some() { 1 } else { 2 };
            }
            3..=5 => {
                let result = match op {
                    3 => exact_engine_carrier::built_drawing(app),
                    4 => exact_engine_carrier::built_drawing_in(app, target.unwrap()),
                    _ => exact_engine_carrier::built_drawing_in(app, std::path::Path::new(hourly.as_ref().unwrap())),
                };
                event = if result.is_ok() { 1 } else { 2 };
                built = Some(result);
            }
            0 => return Ok(built.unwrap().unwrap()),
            6 => return Err(built.unwrap().unwrap_err().into()),
            size if size < -2 => request.resize((-size).try_into().unwrap(), 0),
            _ => panic!("invalid drawing transition {op}"),
        }
    }
}
