    use exact_js_value::{from_json, PlanShapes};
    let invalid = || EventError::ControlPayload("invalid typed view event".into());
    let mut names = Vec::new();
    let mut descriptors = Vec::new();
    let handlers = p.node(site).handlers;
    for id in handlers.iter() {
        let h = p.handler(id);
        let offset = u32::try_from(names.len()).map_err(|_| invalid())?;
        if let Some(name) = p.view_event_name(h) {
            names.extend_from_slice(name.as_bytes());
            descriptors.extend([offset, name.len() as u32, p.action(h.action).params.len]);
        } else {
            descriptors.extend([offset, u32::MAX, 0]);
        }
    }
    let mut spans = vec![0; text.len()];
    let selected =
        regions_k::ffi::cr_named_event(text.as_bytes(), &names, &descriptors, &mut spans).unwrap();
    if selected == -2 {
        return Err(EventError::MissingHandler(EventKind::Message));
    }
    let row = u32::try_from(selected).map_err(|_| invalid())?;
    let h = p.handler(exact_plan::HandlersId(handlers.start + row));
    let mut shapes = PlanShapes::new(p);
    let mut values = Vec::new();
    for (i, id) in p.action(h.action).params.iter().enumerate() {
        let arg = &text[spans[2 * i] as usize..spans[2 * i + 1] as usize];
        let json = serde_json::from_str(arg).map_err(|_| invalid())?;
        let shape = shapes.shape(p.param(id).ty).map_err(|_| invalid())?;
        values.push(from_json(&json, &shape).map_err(|_| invalid())?);
    }
    Ok((h.action, values))
}
