fn lo_definition_run(id: &str, data: &LoDefinition) -> Result<Vec<u32>, String> {
    let (keys, rest) = data.words.split_at(6);
    let (paths, rest) = rest.split_at(data.counts[0]);
    let (exclusive, requires) = rest.split_at(data.counts[1]);
    let mut ends = vec![0; paths.len()];
    let status = lo_port::ffi::lo_units_definition(
        &data.info,
        &data.readings,
        keys,
        paths,
        exclusive,
        requires,
        data.text.as_bytes(),
        &mut ends,
    )
    .unwrap();
    if status == 0 {
        return Ok(ends);
    }
    assert_ne!(status, u64::MAX);
    let path = if status >> 32 != 0 {
        let key = paths[(status >> 32) as usize - 1];
        let start = (key >> 32) as usize;
        &data.text.as_bytes()[start..start + key as u32 as usize]
    } else {
        &[]
    };
    let message = |out: &mut [u8]| {
        lo_port::ffi::lo_units_definition_message(status as u32, id.as_bytes(), path, out).unwrap()
    };
    let mut out = vec![0; message(&mut []) as usize];
    assert!(!out.is_empty());
    assert_eq!(message(&mut out), out.len() as u64);
    Err(String::from_utf8(out).unwrap())
}

fn lo_definition_port(
    mut unit: Unit,
    has_requires: bool,
    measuring: bool,
    settings: &Settings,
) -> Result<Unit, String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("definition") {
        return Ok(unit);
    }
    let valid_tool = unit
        .tool_build
        .as_ref()
        .is_some_and(|t| crate::hourly::artifacts::Plan::key(t, None).is_some());
    let warm_match = unit.warm
        && crate::gate::build_command(&unit.check).as_deref() == Some(unit.check.as_str());
    let data = lo_definition_data(
        &unit,
        has_requires,
        measuring,
        settings.hourly_builds.contains_key(&unit.check),
        valid_tool,
        warm_match,
    );
    let ends = lo_definition_run(&unit.id, &data)?;
    for (path, end) in unit.paths.iter_mut().zip(ends) {
        path.truncate(end as usize);
    }
    Ok(unit)
}

#[cfg(test)]
fn lo_definition_contract() {
    let unit = Unit {
        id: "test".into(),
        check: "true".into(),
        gate: Some(true),
        ..Default::default()
    };
    assert_eq!(
        lo_definition_port(unit, false, false, &Settings::default()).unwrap_err(),
        "test: a blocking row needs budget_ms within 1..60000"
    );
}
