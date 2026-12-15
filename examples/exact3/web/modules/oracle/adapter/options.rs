fn options(
    plan: &Plan,
    surface: &SurfacesRow,
) -> Result<(String, Option<exact_plan::Code>), String> {
    let args: Vec<_> = surface.args.iter().map(|id| plan.surface_arg(id)).collect();
    let (names, ends) = crate::kw::table(args.iter().map(|a| plan.str(a.name)));
    let (kinds, values): (Vec<u8>, Vec<String>) = args
        .iter()
        .map(|a| {
            if !exact_plan::is_literal(plan, plan.code(a.expr)) {
                return (0, String::new());
            }
            match crate::bindings::constant_value(plan, a.expr) {
                Some(Value::Number(n)) if n.is_finite() => (1, serde_json::json!(n).to_string()),
                Some(Value::Bool(b)) => (2, b.to_string()),
                Some(v) if v.as_str().is_some() => (3, v.as_str().unwrap().to_string()),
                _ => (4, String::new()),
            }
        })
        .unzip();
    let (data, offsets) = crate::kw::table(values.iter().map(String::as_str));
    let mut order = vec![0; args.len()];
    let mut scale = [0];
    let mut failure = None;
    let opts = crate::kw::text("options", |dst| {
        let n = crate::kw::k::web_world_options(
            &names, &ends, &kinds, &data, &offsets, &mut order, &mut scale, dst,
        )?;
        if n <= -5 {
            failure = Some((-5 - n) as usize);
            return Ok(0);
        }
        Ok(n)
    });
    if let Some(i) = failure {
        let name = plan.str(args[i].name);
        return Err(format!(
            "world option {name} needs a literal number, boolean or string"
        ));
    }
    Ok((opts, scale[0].checked_sub(1).map(|i| args[i as usize].expr)))
}
