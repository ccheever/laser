fn fields(
    selections: &Selections,
    id: usize,
    scope: &crate::expr::Scope,
) -> Result<Option<Vec<u8>>, String> {
    fn push(out: &mut Vec<u8>, s: &str) {
        out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        out.extend(s.as_bytes());
    }
    let Some(records) = selections.rows.get(&id) else {
        return Ok(None);
    };
    let plan = selections
        .program
        .as_ref()
        .ok_or("missing selection program")?;
    let projected = crate::plan::Plan::new(plan);
    let code = |value: &serde_json::Value| -> Result<_, String> {
        let [offset, len]: [u32; 2] =
            serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
        Ok(exact_plan::Code { offset, len })
    };
    let mut buffer = vec![];
    for (property, record) in records {
        push(&mut buffer, property);
        push(
            &mut buffer,
            &crate::expr::lower(&projected, code(&record["winner"])?, scope)?,
        );
        let inputs = record["inputs"]
            .as_array()
            .ok_or("missing selection inputs")?;
        buffer.extend(u32::try_from(inputs.len()).unwrap().to_le_bytes());
        for input in inputs {
            let at = code(&input["code"])?;
            push(&mut buffer, &input["name"].to_string());
            push(&mut buffer, &crate::expr::lower(&projected, at, scope)?);
            push(
                &mut buffer,
                &serde_json::to_string(&exact_style::SelectionTable::selection_reads(plan, at)?)
                    .unwrap(),
            );
        }
        let guards = record["guards"]
            .as_array()
            .ok_or("missing declaration guards; rebuild development sites")?;
        buffer.extend(u32::try_from(guards.len()).unwrap().to_le_bytes());
        for guard in guards {
            push(
                &mut buffer,
                &crate::expr::lower(&projected, code(guard)?, scope)?,
            );
        }
    }
    Ok(Some(buffer))
}
