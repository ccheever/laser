fn lo_definition_log(id: &str, d: &LoDefinition, result: &Result<Unit, String>) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_DEFINITION_OBSERVATIONS") else {
        return;
    };
    let line = serde_json::to_string(&(
        id,
        d.info,
        &d.readings,
        &d.words,
        d.counts,
        &d.text,
        result.as_ref().map(|u| &u.paths).ok(),
        result.as_ref().err(),
    ))
    .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_definition_cases() {
    let mut seed = 0x70a23bb8;
    for i in 0..1800 {
        let (unit, f) = lo_definition_sample(&mut seed, i);
        let id = unit.id.clone();
        let data = lo_definition_data(&unit, f[0], f[1], f[2], f[3], f[4]);
        let result = lo_definition_reference(unit, f);
        lo_definition_log(&id, &data, &result);
    }
    // Accepted rows that reach the later checks, and a zero reading
    // without a measurement on an hourly row.
    let base = || Unit {
        id: "kept".into(),
        check: "cargo test -p a".into(),
        paths: vec!["a".into()],
        gate: Some(false),
        ..Default::default()
    };
    let mut rows = vec![];
    let mut unit = base();
    unit.exclusive = vec!["a".into(), " b ".into()];
    rows.push((unit, [false; 5]));
    let mut unit = base();
    unit.requires = vec!["which a".into()];
    unit.unavailable_exit = Some(3);
    rows.push((unit, [false, true, false, false, false]));
    let mut unit = base();
    unit.awaited = Some(Awaited { reason: "r".into(), until: "u".into(), diagnostic: None });
    rows.push((unit, [false; 5]));
    let mut unit = base();
    unit.readings_ms = Some([0; 5]);
    rows.push((unit, [false; 5]));
    let mut unit = base();
    unit.readings_ms = Some([0; 5]);
    unit.measured_ms = Some(0);
    rows.push((unit, [false; 5]));
    for (unit, f) in rows {
        let id = unit.id.clone();
        let data = lo_definition_data(&unit, f[0], f[1], f[2], f[3], f[4]);
        let result = lo_definition_reference(unit, f);
        lo_definition_log(&id, &data, &result);
    }
}
