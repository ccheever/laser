pub(crate) fn resource_row(plan: &Plan, row: &ResourcesRow) -> Result<String, String> {
    let name = exact_plan_analysis::surface_record::surface_name(plan, row);
    let metrics = plan.str(row.source) == exact_plan_analysis::canvas_performance::SOURCE;
    let validation = if metrics {
        exact_plan_analysis::canvas_performance::validate(plan, row.ty).map(|_| ())
    } else {
        Ok(())
    };
    let r = crate::ModuleRows::new(plan);
    let mut path = vec![0; 512];
    let mut dst = vec![0; 512];
    let mut flags = [0];
    loop {
        let n = crate::kw::k::web_world_resource_row(
            name.is_some().into(),
            name.is_some_and(|v| plan.facts.worlds.contains(v)).into(),
            metrics.into(),
            validation.is_ok().into(),
            name.unwrap_or("").as_bytes(),
            plan.str(row.name).as_bytes(),
            row.ty.0,
            &r.types,
            &r.fields,
            &r.names,
            &r.ends,
            &mut path,
            &mut flags,
            &mut dst,
        )
        .unwrap();
        match n {
            -1 => {
                dst.resize(crate::kw::grow(dst.len()), 0);
                path.resize(crate::kw::grow(path.len()), 0);
            }
            -5 => return Err("exactSurface shape exceeds depth 32".into()),
            -6 => return Err("exactSurface option element".into()),
            -7 => return Err("exactSurface list element".into()),
            -8 => return Err("exactSurface takes one string-literal surface name".into()),
            -9 => {
                return Err(format!(
                    "exactSurface({:?}) is not declared in app.json \"worlds\"",
                    name.unwrap()
                ))
            }
            -10 => return Err("exactSurface expects a record shape".into()),
            -11 => return Err(validation.unwrap_err()),
            _ => {
                dst.truncate(n.try_into().unwrap());
                if flags[0] != 0 {
                    plan.facts.list_maximum.set(true)
                }
                crate::kw::observed("surface_row");
                return Ok(String::from_utf8(dst).unwrap());
            }
        }
    }
}
