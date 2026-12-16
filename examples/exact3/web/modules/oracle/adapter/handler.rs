pub(crate) fn handler(
    plan: &Plan,
    h: &exact_plan::HandlersRow,
    press: String,
) -> Result<String, String> {
    let Some(name) = plan.view_event_name(h) else {
        return Ok(press);
    };
    let params: Vec<_> = plan
        .action(h.action)
        .params
        .iter()
        .map(|id| plan.param(id).ty.0)
        .collect();
    let r = crate::ModuleRows::new(plan);
    let mut schema = vec![0; 256];
    loop {
        let n = crate::kw::k::web_modules_local_schema(
            &params,
            &r.types,
            &r.fields,
            &r.names,
            &r.ends,
            &mut schema,
        )
        .unwrap();
        match n {
            -1 => schema.resize(crate::kw::grow(schema.len()), 0),
            -5 => return Err("view event type nests deeper than 64".into()),
            -6 | -7 => return Err("missing element type".into()),
            _ => {
                schema.truncate(n.try_into().unwrap());
                break;
            }
        }
    }
    Ok(crate::kw::text("handler", |dst| {
        crate::kw::k::web_modules_local_handler(1, press.as_bytes(), name.as_bytes(), &schema, dst)
    }))
}
