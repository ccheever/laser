fn lo_settings_plan(d: &LoSettings) -> Result<Vec<u32>, String> {
    use lo_port::ffi;
    let mut plan = vec![0; 3 * d.checks.len() + 1];
    let status = ffi::lo_units_settings(
        &d.checks,
        &d.rows,
        &d.tools,
        &d.builds,
        &d.resources,
        &d.names,
        d.text.as_bytes(),
        &mut plan,
    )
    .unwrap();
    if status == 0 {
        plan.pop();
        return Ok(plan);
    }
    assert_ne!(status, u64::MAX);
    let code = status as u32;
    let at = (status >> 32) as usize;
    let key = match code {
        1 => d.resources[2 * (at - 1)],
        2 | 6 | 7 => d.ids[at - 1],
        3..=5 => 0,
        _ => panic!(),
    };
    let start = (key >> 32) as usize;
    let subject = &d.text.as_bytes()[start..start + key as u32 as usize];
    let message =
        |bytes: &mut [u8]| ffi::lo_units_settings_message(code, subject, bytes).unwrap() as usize;
    let mut bytes = vec![0; message(&mut [])];
    assert!(!bytes.is_empty());
    assert_eq!(bytes.len(), message(&mut bytes));
    Err(String::from_utf8(bytes).unwrap())
}

fn lo_settings_port(units: &mut [Unit], settings: &Settings) -> Result<Vec<u32>, String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("settings") {
        return Ok(vec![]);
    }
    let plan = lo_settings_plan(&lo_settings_data(units, settings))?;
    let reasons: Vec<_> = settings.hourly_builds.values().collect();
    let lists: Vec<_> = settings.hourly_resources.values().collect();
    for (u, row) in units.iter_mut().zip(plan.chunks_exact(3)) {
        if row[0] != 0 {
            u.builds = Some(reasons[row[0] as usize - 1].clone());
        }
        match row[1] {
            0 => {}
            u32::MAX => u.exclusive.push("build-directory".into()),
            k => u.exclusive.clone_from(lists[k as usize - 1]),
        }
        assert!(row[2] <= 1);
        u.quiet = row[2] != 0;
    }
    Ok(plan)
}

#[cfg(test)]
fn lo_settings_contract() {
    let mut u = Unit {
        check: "a".into(),
        gate: Some(true),
        ..Default::default()
    };
    let mut s = Settings::default();
    s.hourly_builds.insert("a".into(), "reason".into());
    lo_settings_port(std::slice::from_mut(&mut u), &s).unwrap();
    assert!(u.quiet);
    assert_eq!(u.builds.as_deref(), Some("reason"));
    assert_eq!(u.exclusive, ["build-directory"]);
}
